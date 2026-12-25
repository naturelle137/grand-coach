// SPDX-License-Identifier: EUPL-1.2

//! Re-derivation of **every** row of the shipped theme tables
//! (`theme_table.json`, `pre_theme_table.json`) with the shared analysis, and
//! the search for a valid replacement of a stale row. The command is
//! `cargo run --release -p skat-app --example theme_tables`; the tables are
//! kept current by a slow test over all rows (`docs/testing.md`).

use std::collections::{HashMap, HashSet};
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};

use skat_analysis::with_max_threads;

/// A row of a shipped table that the shared analysis can re-derive.
pub trait TableRow: Clone + PartialEq + Send + Sync {
    /// Theme id, deal and step: no table lists a place twice.
    fn place(&self) -> (&'static str, u64, u16);
    /// Whether `other` may stand in for this row without unbalancing the
    /// drills: the same theme and answer class.
    fn same_kind(&self, other: &Self) -> bool;
    /// Rare themes take replacements from earlier table versions before new
    /// deals are scanned.
    fn is_rare(&self) -> bool;
    /// The row the scan yields today at this row's deal, step and theme.
    fn rederived(&self) -> Option<Self>;
    /// Every row the scan of `deal` yields for this row's theme. Slow.
    fn scan(&self, deal: u64) -> Vec<Self>;
}

/// Where a replacement came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowSource {
    /// The same position, with the analysis' answer of today.
    SamePosition,
    /// A row of an earlier table version that is valid today.
    EarlierVersion,
    /// Another position of the same deal.
    SameDeal,
    /// A deal beyond the table's last one.
    NewDeal,
}

/// A stale row and what takes its place.
#[derive(Clone, Debug, PartialEq)]
pub struct StaleRow<R> {
    /// Index in the table.
    pub index: usize,
    /// A valid row for the same index; `None` if none was found.
    pub replacement: Option<(R, RowSource)>,
}

/// Worker threads: `RAYON_NUM_THREADS` if set (the repository's job limit),
/// else all cores.
fn workers() -> usize {
    std::env::var("RAYON_NUM_THREADS")
        .ok()
        .and_then(|n| n.parse().ok())
        .filter(|&n| n > 0)
        .or_else(|| {
            std::thread::available_parallelism()
                .ok()
                .map(NonZeroUsize::get)
        })
        .unwrap_or(1)
}

/// `f` of every item, in item order, on up to [`workers`] threads with one
/// analysis thread each (results do not depend on the thread count).
fn parallel<T: Sync, U: Send>(items: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, U)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers().min(items.len()))
            .map(|_| {
                scope.spawn(|| {
                    with_max_threads(NonZeroUsize::MIN, || {
                        let mut done = Vec::new();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(item) = items.get(i) else {
                                break done;
                            };
                            done.push((i, f(item)));
                        }
                    })
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("table worker"))
            .collect()
    });
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, u)| u).collect()
}

/// The indices of the rows the shared analysis no longer yields as listed,
/// and of rows whose place an earlier row already takes.
pub fn stale_rows<R: TableRow>(rows: &[R]) -> Vec<usize> {
    let valid = parallel(rows, |row| row.rederived().as_ref() == Some(row));
    let mut places = HashSet::new();
    (0..rows.len())
        .filter(|&i| !(valid[i] && places.insert(rows[i].place())))
        .collect()
}

/// A replacement for every stale row, tried in this order: the same position;
/// for rare themes a row of `earlier` versions (newest first); another
/// position of the same deal; up to `new_deals` deals beyond the table's
/// last one. No replacement takes a place another row holds.
pub fn replace_stale<R: TableRow>(rows: &[R], earlier: &[R], new_deals: u64) -> Vec<StaleRow<R>> {
    let stale = stale_rows(rows);
    let mut taken: HashSet<_> = (0..rows.len())
        .filter(|i| !stale.contains(i))
        .map(|i| rows[i].place())
        .collect();
    // Per theme: a theme may have its own deal range (Null, #832).
    let last_of = |theme: &str| {
        rows.iter()
            .map(R::place)
            .filter(|p| p.0 == theme)
            .map(|p| p.1)
            .max()
            .unwrap_or(0)
    };
    let mut scans: HashMap<(&'static str, u64), Vec<R>> = HashMap::new();
    stale
        .into_iter()
        .map(|index| {
            let row = &rows[index];
            let last = last_of(row.place().0);
            let replacement = replacement(row, earlier, last, new_deals, &taken, &mut scans);
            if let Some((new, _)) = &replacement {
                taken.insert(new.place());
            }
            StaleRow { index, replacement }
        })
        .collect()
}

fn replacement<R: TableRow>(
    row: &R,
    earlier: &[R],
    last: u64,
    new_deals: u64,
    taken: &HashSet<(&'static str, u64, u16)>,
    scans: &mut HashMap<(&'static str, u64), Vec<R>>,
) -> Option<(R, RowSource)> {
    let fits = |new: &R| row.same_kind(new) && !taken.contains(&new.place());
    if let Some(new) = row.rederived().filter(|n| fits(n)) {
        return Some((new, RowSource::SamePosition));
    }
    if row.is_rare()
        && let Some(old) = earlier
            .iter()
            .find(|old| fits(old) && old.rederived().as_ref() == Some(*old))
    {
        return Some((old.clone(), RowSource::EarlierVersion));
    }
    let (theme, deal, _) = row.place();
    let same = scans.entry((theme, deal)).or_insert_with(|| row.scan(deal));
    if let Some(new) = same.iter().find(|n| fits(n)) {
        return Some((new.clone(), RowSource::SameDeal));
    }
    let deals: Vec<u64> = (1..=new_deals).map(|n| last + n).collect();
    for block in deals.chunks(workers()) {
        let unseen: Vec<u64> = block
            .iter()
            .copied()
            .filter(|d| !scans.contains_key(&(theme, *d)))
            .collect();
        for (d, found) in unseen.iter().zip(parallel(&unseen, |d| row.scan(*d))) {
            scans.insert((theme, *d), found);
        }
        if let Some(new) = block
            .iter()
            .flat_map(|d| &scans[&(theme, *d)])
            .find(|n| fits(n))
        {
            return Some((new.clone(), RowSource::NewDeal));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table row whose "analysis" is its own fields: deal `d` yields one
    /// row per step in `scan`, with value `truth(d, step)`.
    #[derive(Clone, Debug, PartialEq)]
    struct Fake {
        deal: u64,
        step: u16,
        value: u64,
        rare: bool,
    }

    /// Deals 1..=3 are the table's; deal 2 lost its position, deals 5 and 7
    /// yield new ones.
    fn truth(deal: u64, step: u16) -> Option<u64> {
        matches!(
            (deal, step),
            (1, 0) | (3, 0) | (3, 1) | (5, 0) | (7, 0) | (9, 0)
        )
        .then_some(deal * 10 + u64::from(step))
    }

    impl TableRow for Fake {
        fn place(&self) -> (&'static str, u64, u16) {
            // Deals from 1000 on stand for a theme with its own range.
            let theme = if self.deal < 1000 { "fake" } else { "far" };
            (theme, self.deal, self.step)
        }
        fn same_kind(&self, other: &Self) -> bool {
            self.rare == other.rare
        }
        fn is_rare(&self) -> bool {
            self.rare
        }
        fn rederived(&self) -> Option<Self> {
            truth(self.deal, self.step).map(|value| Fake {
                value,
                ..self.clone()
            })
        }
        fn scan(&self, deal: u64) -> Vec<Self> {
            (0..2)
                .filter_map(|step| {
                    let value = truth(deal, step)?;
                    Some(Fake {
                        deal,
                        step,
                        value,
                        rare: self.rare,
                    })
                })
                .collect()
        }
    }

    fn row(deal: u64, step: u16, value: u64) -> Fake {
        Fake {
            deal,
            step,
            value,
            rare: false,
        }
    }

    #[test]
    fn every_row_is_checked_and_a_double_place_is_stale() {
        let rows = [row(1, 0, 10), row(3, 0, 99), row(3, 1, 31), row(1, 0, 10)];
        assert_eq!(stale_rows(&rows), vec![1, 3]);
        assert_eq!(stale_rows::<Fake>(&[]), Vec::<usize>::new());
    }

    #[test]
    fn replacements_come_from_the_position_the_deal_then_new_deals() {
        // Row 0: same position, new value. Row 2 lists row 1 again: the
        // deal's other position. Row 3: its deal yields nothing, so the first
        // new deal does; row 4 takes the next one.
        let rows = [
            row(1, 0, 99),
            row(3, 0, 30),
            row(3, 0, 30),
            row(2, 0, 20),
            row(2, 1, 21),
        ];
        let found = replace_stale(&rows, &[], 10);
        let new: Vec<_> = found
            .iter()
            .map(|s| (s.index, s.replacement.clone().unwrap()))
            .collect();
        assert_eq!(
            new,
            vec![
                (0, (row(1, 0, 10), RowSource::SamePosition)),
                (2, (row(3, 1, 31), RowSource::SameDeal)),
                (3, (row(5, 0, 50), RowSource::NewDeal)),
                (4, (row(7, 0, 70), RowSource::NewDeal)),
            ]
        );
        // The search is bounded.
        assert_eq!(replace_stale(&[row(10, 0, 1)], &[], 2)[0].replacement, None);
    }

    #[test]
    fn a_theme_with_its_own_deal_range_does_not_move_the_others_there() {
        let found = replace_stale(&[row(2, 0, 20), row(2000, 0, 1)], &[], 10);
        assert_eq!(
            found[0].replacement,
            Some((row(3, 0, 30), RowSource::NewDeal))
        );
        assert_eq!(found[1].replacement, None);
    }

    #[test]
    fn rare_themes_try_earlier_versions_before_scanning() {
        let rare = |r: Fake| Fake { rare: true, ..r };
        // The first earlier row is stale itself and is passed over.
        let earlier = [rare(row(9, 0, 1)), rare(row(9, 0, 90))];
        let found = replace_stale(&[rare(row(2, 0, 20))], &earlier, 10);
        assert_eq!(
            found[0].replacement,
            Some((rare(row(9, 0, 90)), RowSource::EarlierVersion))
        );
        // A common theme never reads them.
        let found = replace_stale(&[row(2, 0, 20)], &earlier, 10);
        assert_eq!(
            found[0].replacement,
            Some((row(3, 0, 30), RowSource::NewDeal))
        );
    }
}
