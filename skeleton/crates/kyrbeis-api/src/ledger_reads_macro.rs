//! `impl_ledger_reads!` expands `LedgerReads` for one concrete struct with the
//! fields `journal` and `digests`. The real wiring (`impl_backend!`) and the
//! sandbox part (`impl_sandbox_part!`) both call it, so the two sides answer a
//! read the same way (S2.1).

#[macro_export]
macro_rules! impl_ledger_reads {
    ($ty:ty) => {
        impl $crate::backend::LedgerReads for $ty {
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
                    kyrbeis_ledger::list_digests_checked(&self.journal, &self.digests, ledger)
                        .await
                })
            }

            fn get_head<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
                table: &'a str,
                document: &'a str,
                digest: &'a kyrbeis_ledger::domain::journal::DigestId,
            ) -> $crate::backend::BoxFut<
                'a,
                Option<kyrbeis_ledger::domain::journal::RevisionRecord>,
            > {
                Box::pin(async move {
                    let table = kyrbeis_ledger::domain::journal::TableName::new(table)?;
                    let doc = kyrbeis_ledger::domain::journal::DocumentId::new(document)?;
                    kyrbeis_ledger::get_head(
                        &self.journal,
                        &self.digests,
                        ledger,
                        &table,
                        &doc,
                        digest,
                    )
                    .await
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
        }
    };
}
