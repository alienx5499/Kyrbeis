//! Reader for the detached OTS format. Enforces the limits as it reads.
use crate::error::OtsError;
use crate::limits::{MAX_ARG_LEN, MAX_DEPTH, MAX_OPS, MAX_TOTAL_SIZE};
use crate::proof::{
    Attestation, BITCOIN_TAG, MAGIC, Node, Op, PENDING_TAG, Proof, TAG_APPEND, TAG_ATTESTATION,
    TAG_FORK, TAG_PREPEND, TAG_RIPEMD160, TAG_SHA256, VERSION,
};
use crate::varint::read_varuint;

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
    nodes: usize,
}

/// Parse a detached `.ots` proof. Never panics; every failure is typed.
pub fn parse(bytes: &[u8]) -> Result<Proof, OtsError> {
    if bytes.len() > MAX_TOTAL_SIZE {
        return Err(OtsError::TooLarge);
    }
    let mut r = Reader {
        bytes,
        pos: 0,
        nodes: 0,
    };
    let magic = r.take(MAGIC.len()).map_err(|_| OtsError::BadHeader)?;
    if magic != MAGIC {
        return Err(OtsError::BadHeader);
    }
    if read_varuint(r.bytes, &mut r.pos)? != VERSION {
        return Err(OtsError::BadVersion);
    }
    if r.byte()? != TAG_SHA256 {
        return Err(OtsError::BadDigestType);
    }
    let mut digest = [0u8; 32];
    digest.copy_from_slice(r.take(32)?);
    let tree = r.timestamp(0)?;
    if r.pos != bytes.len() {
        return Err(OtsError::TrailingBytes);
    }
    Ok(Proof { digest, tree })
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, OtsError> {
        let b = *self.bytes.get(self.pos).ok_or(OtsError::Truncated)?;
        self.pos += 1;
        Ok(b)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], OtsError> {
        let end = self.pos.checked_add(n).ok_or(OtsError::Truncated)?;
        let s = self.bytes.get(self.pos..end).ok_or(OtsError::Truncated)?;
        self.pos = end;
        Ok(s)
    }

    /// Length-prefixed bytes, capped by `MAX_ARG_LEN`.
    fn var_bytes(&mut self) -> Result<&'a [u8], OtsError> {
        let len = read_varuint(self.bytes, &mut self.pos)?;
        if len > MAX_ARG_LEN as u64 {
            return Err(OtsError::ArgTooLong);
        }
        self.take(len as usize)
    }

    fn count_node(&mut self) -> Result<(), OtsError> {
        self.nodes += 1;
        if self.nodes > MAX_OPS {
            return Err(OtsError::TooManyOps);
        }
        Ok(())
    }

    /// One timestamp: fork children (each led by `0xff`) then a last item.
    fn timestamp(&mut self, depth: usize) -> Result<Node, OtsError> {
        if depth > MAX_DEPTH {
            return Err(OtsError::TooDeep);
        }
        let mut kids = Vec::new();
        loop {
            let tag = self.byte()?;
            if tag == TAG_FORK {
                let inner = self.byte()?;
                kids.push(self.item(inner, depth)?);
            } else {
                let last = self.item(tag, depth)?;
                if kids.is_empty() {
                    return Ok(last);
                }
                kids.push(last);
                return Ok(Node::Fork(kids));
            }
        }
    }

    fn item(&mut self, tag: u8, depth: usize) -> Result<Node, OtsError> {
        self.count_node()?;
        if tag == TAG_ATTESTATION {
            return self.attestation().map(Node::Attest);
        }
        let op = match tag {
            TAG_SHA256 => Op::Sha256,
            TAG_RIPEMD160 => Op::Ripemd160,
            TAG_APPEND => Op::Append(self.var_bytes()?.to_vec()),
            TAG_PREPEND => Op::Prepend(self.var_bytes()?.to_vec()),
            _ => return Err(OtsError::UnknownOp),
        };
        let next = Box::new(self.timestamp(depth + 1)?);
        Ok(Node::Step { op, next })
    }

    fn attestation(&mut self) -> Result<Attestation, OtsError> {
        let tag = self.take(8)?;
        let payload = self.var_bytes()?;
        let mut p = 0usize;
        let att = if tag == BITCOIN_TAG {
            Attestation::Bitcoin {
                height: read_varuint(payload, &mut p)?,
            }
        } else if tag == PENDING_TAG {
            let len = read_varuint(payload, &mut p)?;
            let len = usize::try_from(len).map_err(|_| OtsError::ArgTooLong)?;
            let end = p.checked_add(len).ok_or(OtsError::Truncated)?;
            let raw = payload.get(p..end).ok_or(OtsError::Truncated)?;
            p = end;
            let url = std::str::from_utf8(raw).map_err(|_| OtsError::BadUrl)?;
            Attestation::Pending {
                url: url.to_owned(),
            }
        } else {
            return Err(OtsError::UnknownAttestation);
        };
        if p != payload.len() {
            return Err(OtsError::TrailingBytes);
        }
        Ok(att)
    }
}
