//! Offline mailbox analysis. Caller must authorize and validate snapshot provenance.
#![forbid(unsafe_code)]
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Mailbox {
    pub actor: u64,
    pub generation: u64,
    pub queued: u64,
    pub capacity: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error { Budget, InvalidMailbox, DuplicateActor, Overflow }
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Summary {
    pub actors: usize,
    pub saturated: usize,
    pub empty: usize,
    pub queued: u128,
    pub capacity: u128,
}
/// One actor generation per snapshot. An empty snapshot is not evidence of
/// an idle runtime. Counts describe only supplied rows, not live state.
pub fn summarize(rows: &[Mailbox], max_rows: usize) -> Result<Summary, Error> {
    if rows.len() > max_rows || rows.len() > 100_000 { return Err(Error::Budget); }
    let mut seen = BTreeSet::new();
    let mut s = Summary::default();
    for r in rows {
        if r.actor == 0 || r.generation == 0 || r.capacity == 0 || r.queued > r.capacity {
            return Err(Error::InvalidMailbox);
        }
        if !seen.insert(r.actor) { return Err(Error::DuplicateActor); }
        s.actors += 1;
        s.saturated += usize::from(r.queued == r.capacity);
        s.empty += usize::from(r.queued == 0);
        s.queued = s.queued.checked_add(u128::from(r.queued)).ok_or(Error::Overflow)?;
        s.capacity = s.capacity.checked_add(u128::from(r.capacity)).ok_or(Error::Overflow)?;
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(actor: u64, queued: u64, capacity: u64) -> Mailbox {
        Mailbox { actor, generation: 1, queued, capacity }
    }
    #[test]
    fn exact_totals_beyond_u64() {
        let s = summarize(&[row(1,u64::MAX,u64::MAX), row(2,0,u64::MAX)],2).unwrap();
        assert_eq!(s, Summary { actors:2, saturated:1, empty:1, queued:u128::from(u64::MAX), capacity:2*u128::from(u64::MAX) });
    }
    #[test]
    fn rejects_stale_or_duplicate_identity_and_invalid_capacity() {
        let r = row(1,0,1);
        assert_eq!(summarize(&[r,Mailbox {generation:2,..r}],2),Err(Error::DuplicateActor));
        assert_eq!(summarize(&[Mailbox {generation:0,..r}],1),Err(Error::InvalidMailbox));
        assert_eq!(summarize(&[row(1,2,1)],1),Err(Error::InvalidMailbox));
        assert_eq!(summarize(&[row(1,0,0)],1),Err(Error::InvalidMailbox));
        assert_eq!(summarize(&[r],0),Err(Error::Budget));
    }
    #[test]
    fn exhaustive_small_snapshots() {
        for a in 0..=3 { for b in 0..=3 {
            let s = summarize(&[row(1,a,3),row(2,b,3)],2).unwrap();
            assert_eq!(s.queued,u128::from(a+b));
            assert_eq!(s.saturated,usize::from(a==3)+usize::from(b==3));
            assert_eq!(s.empty,usize::from(a==0)+usize::from(b==0));
        }}
        assert_eq!(summarize(&[],0).unwrap(),Summary::default());
    }
}
