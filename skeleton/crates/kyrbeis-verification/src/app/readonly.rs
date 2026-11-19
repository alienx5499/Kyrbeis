//! Wrappers that expose one read method of an existing port and nothing else.
use super::ports::{AnchorRead, DigestRead, HeaderRead, JournalRead, MirrorRead};
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::{AnchorStore, BitcoinHeaders};
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionRecord, RevisionSeq};
use kyrbeis_ledger::{AppError, DigestStore, JournalStore};

pub struct ReadJournal<'a, S: JournalStore>(pub &'a S);
pub struct ReadDigests<'a, S: DigestStore>(pub &'a S);
pub struct ReadAnchors<'a, S: AnchorStore>(pub &'a S);
pub struct ReadMirror<'a, S: Mirror>(pub &'a S);
pub struct ReadHeaders<'a, S: BitcoinHeaders>(pub &'a S);

impl<S: JournalStore> JournalRead for ReadJournal<'_, S> {
    async fn revisions(
        &self,
        l: &LedgerId,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        self.0.revisions_lenient(l, 0..u64::MAX).await
    }
}

impl<S: DigestStore> DigestRead for ReadDigests<'_, S> {
    async fn digests(&self, l: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError> {
        self.0.list(l).await
    }
}

impl<S: AnchorStore> AnchorRead for ReadAnchors<'_, S> {
    async fn anchors(&self, ids: &[DigestId]) -> Result<Vec<Anchor>, AppError> {
        Ok(self.0.get_many(ids).await?)
    }
}

impl<S: Mirror> MirrorRead for ReadMirror<'_, S> {
    async fn entries(&self, l: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        self.0.entries(l).await
    }
}

impl<S: BitcoinHeaders> HeaderRead for ReadHeaders<'_, S> {
    async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError> {
        Ok(self.0.header(h).await?)
    }
}
