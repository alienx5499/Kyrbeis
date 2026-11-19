// Stand-in for the anchor, mirror and header sources: a sandbox has none.
use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_verification::app::{AnchorRead, HeaderRead, MirrorRead};

/// Answers every read with nothing.
pub struct Absent;

impl AnchorRead for Absent {
    async fn anchors(&self, _ids: &[DigestId]) -> Result<Vec<Anchor>, AppError> {
        Ok(Vec::new())
    }
}

impl MirrorRead for Absent {
    async fn entries(&self, _l: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        Ok(Vec::new())
    }
}

impl HeaderRead for Absent {
    async fn header(&self, _h: u64) -> Result<Option<BlockHeader>, AppError> {
        Ok(None)
    }
}
