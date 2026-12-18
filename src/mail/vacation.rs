//! # Vacation
//!
//! The auto-reply capabilities: its reading, [`PimVacationGet`], and its
//! change, [`PimVacationSet`], on the account rather than on a mailbox,
//! each taking its params ([`PimVacationGetParams`],
//! [`PimVacationSetParams`]) and answering [`PimVacation`];
//! [`pim_vacation_date`] writes a date as [`PimVacation`] carries it.

use alloc::string::String;

use chrono::{DateTime, SecondsFormat, Utc};
use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    session::PimBackend,
};

/// The reading of the auto-reply, unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimVacationGet<V>: PimBackend {
    /// Reads the auto-reply.
    async fn vacation_get(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimVacationGetParams,
    ) -> Result<PimVacation> {
        Err(PimError::new(PimErrorCode::Unsupported, "vacation get"))
    }
}

/// What a reading of the auto-reply asks: nothing, the auto-reply being
/// the account's.
#[derive(Clone, Copy, Debug, Default)]
pub struct PimVacationGetParams;

/// The change of what the patch names of the auto-reply, unsupported by
/// default: the auto-reply as it then stands.
#[allow(async_fn_in_trait)]
pub trait PimVacationSet<V>: PimBackend {
    /// Changes the auto-reply.
    async fn vacation_set(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimVacationSetParams<'_>,
    ) -> Result<PimVacation> {
        Err(PimError::new(PimErrorCode::Unsupported, "vacation set"))
    }
}

/// What a change of the auto-reply asks: `patch` applied.
#[derive(Clone, Copy, Debug)]
pub struct PimVacationSetParams<'a> {
    /// What changes.
    pub patch: &'a PimVacationPatch,
}

/// The auto-reply of an account, off with nothing set by default.
#[derive(Default)]
pub struct PimVacation {
    /// Whether it answers.
    pub enabled: bool,
    /// When it starts answering, as [`pim_vacation_date`] writes it, or as
    /// the backend wrote it when it does not read as a date.
    pub start: Option<String>,
    /// When it stops answering, written as the start.
    pub end: Option<String>,
    /// The subject of the reply.
    pub subject: Option<String>,
    /// The plain text body of the reply.
    pub text: Option<String>,
    /// The HTML body of the reply.
    pub html: Option<String>,
}

/// What a change of the auto-reply names: a field `None` is kept,
/// `Some(None)` cleared.
#[derive(Clone, Debug, Default)]
pub struct PimVacationPatch {
    /// Whether it answers.
    pub enabled: Option<bool>,
    /// When it starts answering.
    pub start: Option<Option<DateTime<Utc>>>,
    /// When it stops answering.
    pub end: Option<Option<DateTime<Utc>>>,
    /// The subject of the reply.
    pub subject: Option<Option<String>>,
    /// The plain text body of the reply.
    pub text: Option<Option<String>>,
    /// The HTML body of the reply.
    pub html: Option<Option<String>>,
}

/// A date of the auto-reply, RFC 3339 in UTC to the second.
pub fn pim_vacation_date(date: DateTime<Utc>) -> String {
    date.to_rfc3339_opts(SecondsFormat::Secs, true)
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use crate::mail::vacation::*;

    #[test]
    fn a_date_is_written_in_utc_to_the_second() {
        let date = Utc.with_ymd_and_hms(2026, 12, 24, 10, 0, 0).unwrap();
        let date = date + chrono::TimeDelta::milliseconds(500);
        assert_eq!("2026-12-24T10:00:00Z", pim_vacation_date(date));
    }
}
