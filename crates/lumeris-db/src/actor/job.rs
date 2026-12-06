//! Job tree helpers. They reach the client through packets; login uses `is_rebirth` too.

use crate::global::{JobType, PcJob};

/// Tree base `b` (1st job) when `job` is one of `b, b+2, b+4, b+6`; the 48 defined tree jobs only.
fn tree(job: PcJob) -> Option<u16> {
    let j = job.0;
    let b = (j.checked_sub(1)? / 10) * 10 + 1;
    (b <= 111 && (j - b).is_multiple_of(2) && j - b <= 6).then_some(b)
}

pub fn job_basic(job: PcJob) -> PcJob {
    tree(job).map_or(PcJob::NOVICE, PcJob)
}

pub fn job_2x(job: PcJob) -> PcJob {
    tree(job).map_or(PcJob::NOVICE, |b| PcJob(b + 2))
}

pub fn job_2t(job: PcJob) -> PcJob {
    tree(job).map_or(PcJob::NOVICE, |b| PcJob(b + 4))
}

pub fn job_3(job: PcJob) -> PcJob {
    tree(job).map_or(PcJob::JOKER, |b| PcJob(b + 6))
}

pub fn job_type(job: PcJob) -> JobType {
    match tree(job) {
        Some(1..=31) => JobType::Fighter,
        Some(41..=71) => JobType::SpellUser,
        Some(_) => JobType::BackPacker,
        None => JobType::Novice,
    }
}

/// Reborn when `job == job_3(job)`, so JOKER counts as reborn.
pub fn is_rebirth(job: PcJob) -> bool {
    job == job_3(job)
}
