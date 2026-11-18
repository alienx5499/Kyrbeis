//! `impl_backend!` expands `Backend` for one concrete wiring struct, so `Send`
//! is checked on concrete types and not on generics (design D1).
//! The wiring must have the fields `journal`, `digests`, `anchors`, `mirror`,
//! `headers`, `clock`, `ids`, `catalog` and `worker` (an `AnchorWorker`).

#[macro_export]
macro_rules! impl_backend {
    ($wiring:ty) => {
        impl $crate::backend::Backend for $wiring {
            fn create_ledger<'a>(
                &'a self,
                name: String,
            ) -> $crate::backend::BoxFut<'a, kyrbeis_ledger::domain::journal::LedgerId> {
                Box::pin(async move {
                    let id = kyrbeis_ledger::create_ledger(
                        &self.journal,
                        &self.ids,
                        kyrbeis_ledger::CreateLedger { name },
                    )
                    .await?;
                    $crate::catalog::Catalog::note_created(&self.catalog, &id);
                    Ok(id)
                })
            }

            fn create_table<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                name: String,
            ) -> $crate::backend::BoxFut<'a, ()> {
                Box::pin(async move {
                    kyrbeis_ledger::create_table(
                        &self.journal,
                        kyrbeis_ledger::CreateTable {
                            ledger: ledger.clone(),
                            name,
                        },
                    )
                    .await
                })
            }

            fn commit_block<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                request: $crate::requests::BlockRequest,
            ) -> $crate::backend::BoxFut<'a, kyrbeis_ledger::domain::journal::BlockHeight> {
                Box::pin(async move {
                    let at = kyrbeis_ledger::Clock::now(&self.clock);
                    let writes = request.into_writes(&at)?;
                    kyrbeis_ledger::commit_block(
                        &self.journal,
                        kyrbeis_ledger::CommitBlock {
                            ledger: ledger.clone(),
                            writes,
                        },
                    )
                    .await
                })
            }

            fn issue_digest<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
            ) -> $crate::backend::BoxFut<'a, kyrbeis_ledger::domain::journal::DigestId> {
                Box::pin(async move {
                    kyrbeis_ledger::issue_digest(
                        &self.journal,
                        &self.digests,
                        &self.clock,
                        &self.ids,
                        kyrbeis_ledger::IssueDigest {
                            ledger: ledger.clone(),
                        },
                    )
                    .await
                })
            }

            fn get_document<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                table: &'a str,
                document: &'a str,
            ) -> $crate::backend::BoxFut<
                'a,
                Option<kyrbeis_ledger::domain::journal::RevisionRecord>,
            > {
                Box::pin(async move {
                    let table = kyrbeis_ledger::domain::journal::TableName::new(table)?;
                    let doc = kyrbeis_ledger::domain::journal::DocumentId::new(document)?;
                    kyrbeis_ledger::get_document(&self.journal, ledger, &table, &doc).await
                })
            }

            fn get_history<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                table: &'a str,
                document: &'a str,
            ) -> $crate::backend::BoxFut<
                'a,
                Vec<kyrbeis_ledger::domain::journal::RevisionRecord>,
            > {
                Box::pin(async move {
                    let table = kyrbeis_ledger::domain::journal::TableName::new(table)?;
                    let doc = kyrbeis_ledger::domain::journal::DocumentId::new(document)?;
                    kyrbeis_ledger::get_history(&self.journal, ledger, &table, &doc).await
                })
            }

            fn list_digests<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
            ) -> $crate::backend::BoxFut<
                'a,
                Vec<(
                    kyrbeis_ledger::domain::journal::DigestId,
                    kyrbeis_ledger::domain::journal::Digest,
                )>,
            > {
                Box::pin(async move {
                    // An unknown ledger is an error, not an empty list.
                    kyrbeis_ledger::JournalStore::load_tip(&self.journal, ledger).await?;
                    kyrbeis_ledger::DigestStore::list(&self.digests, ledger).await
                })
            }

            fn prove_inclusion<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                seq: u64,
                digest: &'a kyrbeis_ledger::domain::journal::DigestId,
            ) -> $crate::backend::BoxFut<
                'a,
                (kyrbeis_ledger::InclusionProof, kyrbeis_ledger::Hash),
            > {
                Box::pin(async move {
                    kyrbeis_ledger::prove_inclusion(
                        &self.journal,
                        &self.digests,
                        ledger,
                        seq,
                        digest,
                    )
                    .await
                })
            }

            fn prove_consistency<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                old: &'a kyrbeis_ledger::domain::journal::DigestId,
                new: &'a kyrbeis_ledger::domain::journal::DigestId,
            ) -> $crate::backend::BoxFut<'a, kyrbeis_ledger::ConsistencyProof> {
                Box::pin(async move {
                    kyrbeis_ledger::prove_consistency(
                        &self.journal,
                        &self.digests,
                        ledger,
                        old,
                        new,
                    )
                    .await
                })
            }

            fn get_anchor<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                digest: &'a kyrbeis_ledger::domain::journal::DigestId,
            ) -> $crate::backend::BoxFut<
                'a,
                Option<kyrbeis_anchoring::domain::anchor::Anchor>,
            > {
                Box::pin(async move {
                    let found =
                        kyrbeis_anchoring::app::ports::AnchorStore::get(&self.anchors, digest)
                            .await?;
                    Ok(found.filter(|a| &a.ledger == ledger))
                })
            }

            fn verify<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
            ) -> $crate::backend::VerifyFut<'a, kyrbeis_verification::domain::Report> {
                use kyrbeis_verification::app::{
                    ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror,
                };
                Box::pin(async move {
                    // An empty range checks the ledger exists without decoding rows,
                    // so a stored row that cannot be decoded still reaches the report.
                    kyrbeis_ledger::JournalStore::revisions_lenient(&self.journal, ledger, 0..0)
                        .await?;
                    kyrbeis_verification::app::verify_ledger(
                        &ReadJournal(&self.journal),
                        &ReadDigests(&self.digests),
                        &ReadAnchors(&self.anchors),
                        &ReadMirror(&self.mirror),
                        &ReadHeaders(&self.headers),
                        &self.clock,
                        ledger,
                        &kyrbeis_verification::domain::VerifyConfig::default(),
                    )
                    .await
                })
            }

            fn digest_pass<'a>(
                &'a self,
            ) -> $crate::backend::BoxFut<'a, Vec<kyrbeis_ledger::domain::journal::DigestId>> {
                Box::pin(async move {
                    $crate::loops::digest::run(
                        &self.journal,
                        &self.digests,
                        &self.clock,
                        &self.ids,
                        &self.catalog,
                    )
                    .await
                })
            }

            fn anchor_pass<'a>(&'a self) -> $crate::backend::BoxFut<'a, $crate::backend::AnchorPass> {
                Box::pin(async move {
                    let tick = self.worker.tick().await?;
                    let published = $crate::loops::mirror_sync::sync(
                        &self.digests,
                        &self.anchors,
                        &self.mirror,
                        &self.catalog,
                    )
                    .await?;
                    Ok($crate::backend::AnchorPass { tick, published })
                })
            }

            fn ledger_ids<'a>(
                &'a self,
            ) -> $crate::backend::BoxFut<'a, Vec<kyrbeis_ledger::domain::journal::LedgerId>> {
                Box::pin(async move { $crate::catalog::Catalog::ledger_ids(&self.catalog).await })
            }
        }
    };
}
