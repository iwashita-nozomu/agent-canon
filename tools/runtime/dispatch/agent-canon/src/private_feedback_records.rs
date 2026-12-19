// @dependency-start
// contract implementation
// responsibility Owns provider-neutral source records shared by private feedback, wiki, and optional indexes.
// upstream design ../../../../../documents/runtime/private-feedback-knowledge.md owns private source identity and metadata boundaries.
// downstream implementation private_feedback.rs collects authorized source records.
// downstream implementation private_feedback_index.rs indexes source records when the optional provider is enabled.
// @dependency-end

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceRecord {
    pub(crate) locator: String,
    pub(crate) content_digest: String,
    pub(crate) bytes: Vec<u8>,
    pub(crate) storage: BTreeSet<String>,
    pub(crate) source_revision: BTreeSet<String>,
    pub(crate) source_time: BTreeSet<String>,
}
