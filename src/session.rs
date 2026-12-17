//! # Session
//!
//! The session a backend keeps between calls, [`PimSession`], stateless
//! by default, and what an application keeps across its commands,
//! [`PimKept`]: kept while the commands succeed, dropped once one fails
//! or loses its session.

use io_free::io::Io;

use crate::error;

/// The session a backend keeps between calls, none by default.
#[allow(async_fn_in_trait)]
pub trait PimSession<V> {
    /// Opens the session before a command, the one kept when not lost, so
    /// that an unreachable server fails the command before anything runs.
    async fn session_open(&mut self, _io: Io<V>) -> error::Result<()> {
        Ok(())
    }

    /// Keeps the session alive for an idle caller.
    async fn session_keep(&mut self, _io: Io<V>) -> error::Result<()> {
        Ok(())
    }

    /// Whether a call lost the session, every later one being refused.
    fn session_lost(&self) -> bool {
        false
    }
}

/// What an application keeps across its commands, such as an account and
/// its backends: opened by the first command, kept while they succeed,
/// dropped once one fails or loses its session.
pub struct PimKept<T> {
    /// What is kept, `None` before the first command and once dropped.
    pub kept: Option<T>,
}

impl<T> PimKept<T> {
    /// Runs `command` on what is kept, opened with `open` when nothing is,
    /// then drops it when the command failed or `lost` tells it lost its
    /// session.
    pub fn run<R, E>(
        &mut self,
        open: impl FnOnce() -> Result<T, E>,
        lost: impl FnOnce(&T) -> bool,
        command: impl FnOnce(&mut T) -> Result<R, E>,
    ) -> Result<R, E> {
        let kept = match &mut self.kept {
            Some(kept) => kept,
            slot => slot.insert(open()?),
        };

        let result = command(kept);

        if result.is_err() || lost(kept) {
            self.kept = None;
        }

        result
    }

    /// Keeps what is kept alive with `alive`, nothing when nothing is,
    /// dropping it when that fails.
    pub fn keep<E>(&mut self, alive: impl FnOnce(&mut T) -> Result<(), E>) -> Result<(), E> {
        let Some(kept) = &mut self.kept else {
            return Ok(());
        };

        let result = alive(kept);

        if result.is_err() {
            self.kept = None;
        }

        result
    }
}

impl<T> Default for PimKept<T> {
    fn default() -> Self {
        Self { kept: None }
    }
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use crate::session::*;

    /// A session counting the commands it ran, lost once told so.
    struct Counted {
        commands: usize,
        lost: bool,
    }

    fn open(opened: &Cell<usize>) -> Result<Counted, ()> {
        opened.set(opened.get() + 1);
        Ok(Counted {
            commands: 0,
            lost: false,
        })
    }

    fn command(counted: &mut Counted) -> Result<usize, ()> {
        counted.commands += 1;
        Ok(counted.commands)
    }

    #[test]
    fn a_session_is_kept_until_a_command_fails() {
        let (mut kept, opened) = (PimKept::default(), Cell::new(0));
        let lost = |counted: &Counted| counted.lost;

        assert_eq!(Ok(1), kept.run(|| open(&opened), lost, command));
        assert_eq!(Ok(2), kept.run(|| open(&opened), lost, command));
        assert_eq!(1, opened.get());

        let failed = kept.run(|| open(&opened), lost, |_| Err::<(), ()>(()));
        assert_eq!(Err(()), failed);
        assert!(kept.kept.is_none());

        assert_eq!(Ok(1), kept.run(|| open(&opened), lost, command));
        assert_eq!(2, opened.get());
    }

    #[test]
    fn a_lost_session_is_dropped_after_its_command() {
        let (mut kept, opened) = (PimKept::default(), Cell::new(0));
        let lose = |counted: &mut Counted| {
            counted.lost = true;
            Ok::<(), ()>(())
        };

        assert_eq!(Ok(()), kept.run(|| open(&opened), |c| c.lost, lose));
        assert!(kept.kept.is_none());
        assert_eq!(Ok(1), kept.run(|| open(&opened), |c| c.lost, command));
        assert_eq!(2, opened.get());
    }

    #[test]
    fn a_failed_open_keeps_nothing() {
        let mut kept = PimKept::<Counted>::default();
        let failed = kept.run(|| Err("unreachable"), |_| false, |_| Ok(()));
        assert_eq!(Err("unreachable"), failed);
        assert!(kept.kept.is_none());
    }

    #[test]
    fn keeping_alive_drops_on_failure_and_opens_nothing() {
        let mut kept = PimKept::<Counted>::default();
        assert_eq!(Ok(()), kept.keep(|_| Err("never called")));

        kept.kept = open(&Cell::new(0)).ok();
        assert_eq!(Ok(()), kept.keep(|_| Ok::<(), ()>(())));
        assert!(kept.kept.is_some());
        assert_eq!(Err(()), kept.keep(|_| Err(())));
        assert!(kept.kept.is_none());
    }
}
