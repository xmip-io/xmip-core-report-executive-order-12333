#![forbid(unsafe_code)]
//! Executive Order 12333, United States Intelligence Activities, of
//! 1981-12-04, as amended by Executive Orders 13284, 13355 and 13470, the
//! last of 2008 (ADR-0072, amendment 2026-12-09).
//!
//! It compels no provider: no clause directs a private party, and an
//! element of the intelligence community works with one only by a contract
//! whose sponsorship it need not reveal (section 2.7). It is how the
//! National Security Agency collects signals intelligence by its own means,
//! including clandestine ones (section 1.7(c)(1)), inside or outside the
//! United States (section 1.3(b)(19)); Part 2's limits protect United
//! States persons only. Executive Order 14086 of 2022-10-07, in force on
//! 2026-12-09, asks such collection to be necessary and proportionate for
//! every person and gives a qualifying state's residents a redress, which
//! the EU-US Data Privacy Framework rests on.
//!
//! What it reaches is what crosses a wire or is kept where its collection
//! reaches, unasked by anyone the installation chose; what the Quest
//! probes is the installation's exposure, through xmip-core-report-exposure's four
//! exposure requirements, each cited here, and the wire.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};

/// Executive Order 12333.
#[derive(Clone, Copy, Debug)]
pub struct ExecutiveOrder12333;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "Sections 1.3(b)(19) and 1.7(c)(1)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Section 1.7(c)(1)",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "Sections 1.7(c)(1) and 2.4",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "Section 2.7",
    },
    &EncryptionInTransit {
        citation: "Sections 1.7(c)(1) and 2.4",
    },
];

impl Regulation for ExecutiveOrder12333 {
    fn name(&self) -> &'static str {
        "Executive Order 12333"
    }

    fn title(&self) -> &'static str {
        "Executive Order 12333, United States Intelligence Activities (1981), as amended by \
         Executive Orders 13284, 13355 and 13470"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
