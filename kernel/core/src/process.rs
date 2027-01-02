//! Parent and child bookkeeping. A record outlives its child until the parent waits,
//! so an exit status is never lost and a process number is never reused.

/// What a parent learns about `pid`.
#[derive(Debug, Eq, PartialEq)]
pub enum Wait<S, O> {
    NotChild,
    Running,
    /// The record is gone; the caller now owns the child's resources.
    Done(O, S),
}

struct Child<S, O> {
    pid: u64,
    parent: u64,
    resources: S,
    outcome: Option<O>,
}

pub struct Children<S, O, const N: usize>([Option<Child<S, O>>; N]);

impl<S, O, const N: usize> Default for Children<S, O, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S, O, const N: usize> Children<S, O, N> {
    pub const fn new() -> Self {
        Self([const { None }; N])
    }

    pub fn is_full(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }

    /// Gives `resources` back if there is no room.
    pub fn insert(&mut self, parent: u64, pid: u64, resources: S) -> Result<(), S> {
        match self.0.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(Child {
                    pid,
                    parent,
                    resources,
                    outcome: None,
                });
                Ok(())
            }
            None => Err(resources),
        }
    }

    /// Records how `pid` ended. Unknown numbers are ignored.
    pub fn finish(&mut self, pid: u64, outcome: O) {
        if let Some(child) = self.0.iter_mut().flatten().find(|c| c.pid == pid) {
            child.outcome = Some(outcome);
        }
    }

    pub fn wait(&mut self, parent: u64, pid: u64) -> Wait<S, O> {
        let Some(slot) = self.0.iter_mut().find(|slot| {
            slot.as_ref()
                .is_some_and(|c| c.pid == pid && c.parent == parent)
        }) else {
            return Wait::NotChild;
        };
        match slot.take() {
            Some(Child {
                outcome: Some(outcome),
                resources,
                ..
            }) => Wait::Done(outcome, resources),
            running => {
                *slot = running;
                Wait::Running
            }
        }
    }

    /// Removes any record, for clean-up once no thread is left.
    pub fn pop(&mut self) -> Option<S> {
        self.0
            .iter_mut()
            .find_map(Option::take)
            .map(|c| c.resources)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_parent_reaps_once() {
        let mut children = Children::<char, u8, 1>::new();
        assert_eq!(children.insert(1, 2, 'a'), Ok(()));
        assert_eq!(children.insert(1, 3, 'b'), Err('b'));
        assert_eq!(children.wait(1, 2), Wait::Running);
        children.finish(2, 7);
        assert_eq!(children.wait(9, 2), Wait::NotChild);
        assert_eq!(children.wait(1, 2), Wait::Done(7, 'a'));
        assert_eq!(children.wait(1, 2), Wait::NotChild);
        assert!(!children.is_full());
    }
}
