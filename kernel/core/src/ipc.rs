//! Message passing between processes: bounded endpoints reached through capabilities.
//!
//! A process names an endpoint only by a handle into its own capability table, which
//! the kernel fills. No hardware access: tested on the host.

use crate::shm::Grant;

/// Longest message, in bytes.
pub const MAX_MESSAGE: usize = 64;
/// Messages an endpoint holds before senders must wait.
pub const QUEUE_DEPTH: usize = 4;
/// Capability slots per thread.
pub const MAX_HANDLES: usize = 4;

pub const SEND: u8 = 1;
pub const RECEIVE: u8 = 2;

/// The right to use one endpoint in the ways `rights` allows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capability {
    pub endpoint: usize,
    pub rights: u8,
}

/// The capabilities of one thread.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Handles([Option<Capability>; MAX_HANDLES]);

impl Handles {
    pub const EMPTY: Self = Self([None; MAX_HANDLES]);

    /// Handles 0, 1, ... in the order given. `None` if there are too many.
    pub fn new(capabilities: &[Capability]) -> Option<Self> {
        let mut handles = Self::EMPTY;
        if capabilities.len() > MAX_HANDLES {
            return None;
        }
        for (slot, &capability) in handles.0.iter_mut().zip(capabilities) {
            *slot = Some(capability);
        }
        Some(handles)
    }

    /// The endpoint behind `handle`, if it is held with `right`. `handle` is hostile.
    pub fn endpoint(&self, handle: u64, right: u8) -> Option<usize> {
        let capability = (*self.0.get(usize::try_from(handle).ok()?)?)?;
        (capability.rights & right == right).then_some(capability.endpoint)
    }

    /// A capability to hand to a child: never more rights than are held.
    pub fn delegate(&self, handle: u64, rights: u64) -> Option<Capability> {
        let rights = u8::try_from(rights).ok().filter(|&r| r != 0)?;
        let endpoint = self.endpoint(handle, rights)?;
        Some(Capability { endpoint, rights })
    }

    /// Whether this thread holds any of `rights` on `endpoint`.
    pub fn holds(&self, endpoint: usize, rights: u8) -> bool {
        self.0
            .iter()
            .flatten()
            .any(|c| c.endpoint == endpoint && c.rights & rights != 0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Message {
    /// Set by the kernel, never by the sender.
    pub sender: usize,
    length: usize,
    data: [u8; MAX_MESSAGE],
    /// Shared memory access travelling with the message; it holds one reference.
    pub grant: Option<Grant>,
}

impl Message {
    const EMPTY: Self = Self {
        sender: 0,
        length: 0,
        data: [0; MAX_MESSAGE],
        grant: None,
    };

    /// `None` if `bytes` is too long.
    pub fn new(sender: usize, bytes: &[u8]) -> Option<Self> {
        let mut message = Self::EMPTY;
        message.data.get_mut(..bytes.len())?.copy_from_slice(bytes);
        message.sender = sender;
        message.length = bytes.len();
        Some(message)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data[..self.length]
    }
}

/// A first-in, first-out queue of messages.
#[derive(Clone, Copy)]
pub struct Endpoint {
    queue: [Message; QUEUE_DEPTH],
    first: usize,
    count: usize,
}

impl Endpoint {
    pub const EMPTY: Self = Self {
        queue: [Message::EMPTY; QUEUE_DEPTH],
        first: 0,
        count: 0,
    };

    pub fn is_full(&self) -> bool {
        self.count == QUEUE_DEPTH
    }

    /// The oldest message, left in place.
    pub fn peek(&self) -> Option<&Message> {
        (self.count > 0).then(|| &self.queue[self.first])
    }

    /// `false` if the queue is full.
    pub fn push(&mut self, message: Message) -> bool {
        if self.is_full() {
            return false;
        }
        self.queue[(self.first + self.count) % QUEUE_DEPTH] = message;
        self.count += 1;
        true
    }

    /// Removes the oldest message and erases its slot.
    pub fn pop(&mut self) {
        if self.count > 0 {
            self.queue[self.first] = Message::EMPTY;
            self.first = (self.first + 1) % QUEUE_DEPTH;
            self.count -= 1;
        }
    }
}

#[cfg(test)]
mod delegation_tests {
    use super::*;

    #[test]
    fn a_child_never_gets_more_than_the_parent() {
        let parent = Handles::new(&[Capability {
            endpoint: 1,
            rights: SEND,
        }])
        .unwrap();
        assert_eq!(parent.delegate(0, u64::from(SEND)).unwrap().endpoint, 1);
        for (handle, rights) in [(0, 2), (0, 3), (0, 0), (0, 257), (1, 1), (u64::MAX, 1)] {
            assert_eq!(parent.delegate(handle, rights), None, "{handle} {rights}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_grants_only_its_rights() {
        let handles = Handles::new(&[Capability {
            endpoint: 3,
            rights: SEND,
        }])
        .unwrap();
        assert_eq!(handles.endpoint(0, SEND), Some(3));
        assert_eq!(handles.endpoint(0, RECEIVE), None);
        assert_eq!(handles.endpoint(1, SEND), None);
        assert_eq!(handles.endpoint(u64::MAX, SEND), None);
        assert!(handles.holds(3, SEND) && !handles.holds(3, RECEIVE));
        assert!(Handles::new(
            &[Capability {
                endpoint: 0,
                rights: SEND
            }; MAX_HANDLES + 1]
        )
        .is_none());
    }

    #[test]
    fn messages_leave_in_order_and_the_queue_is_bounded() {
        let mut endpoint = Endpoint::EMPTY;
        let message = |n: u8| Message::new(1, &[n]).unwrap();
        // Several rounds, so that the ring wraps.
        for round in 0..3 {
            for n in 0..QUEUE_DEPTH as u8 {
                assert!(endpoint.push(message(round * 10 + n)));
            }
            assert!(!endpoint.push(message(99)));
            for n in 0..QUEUE_DEPTH as u8 {
                assert_eq!(endpoint.peek().unwrap().bytes(), [round * 10 + n]);
                endpoint.pop();
            }
            assert!(endpoint.peek().is_none());
        }
    }

    #[test]
    fn oversized_messages_are_refused() {
        assert!(Message::new(1, &[0; MAX_MESSAGE]).is_some());
        assert!(Message::new(1, &[0; MAX_MESSAGE + 1]).is_none());
    }
}
