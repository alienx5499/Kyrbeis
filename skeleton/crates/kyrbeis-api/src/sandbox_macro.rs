//! `impl_sandbox_part!` expands `SandboxPart` for one concrete struct, the
//! way `impl_backend!` does for the real side, so `Send` is checked on
//! concrete types. The struct needs the fields `journal`, `digests`,
//! `registry`, `tamper`, `clock` and `ids`.

#[macro_export]
macro_rules! impl_sandbox_part {
    ($part:ty) => {
        impl $crate::sandbox_part::SandboxPart for $part {
            fn create<'a>(
                &'a self,
            ) -> $crate::backend::SandboxFut<'a, kyrbeis_ledger::domain::journal::LedgerId> {
                Box::pin(async move {
                    kyrbeis_sandbox::app::create_sandbox(
                        &self.journal,
                        &self.digests,
                        &self.ids,
                        &self.clock,
                        &self.registry,
                        &self.tamper,
                    )
                    .await
                })
            }

            fn purge<'a>(&'a self) -> $crate::backend::SandboxFut<'a, ()> {
                Box::pin(async move {
                    kyrbeis_sandbox::app::purge_expired_sandboxes(&self.registry, &self.clock)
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

            fn verify<'a>(
                &'a self,
                ledger: &'a kyrbeis_ledger::domain::journal::LedgerId,
            ) -> $crate::backend::VerifyFut<'a, kyrbeis_verification::domain::Report> {
                Box::pin(async move {
                    kyrbeis_sandbox::app::verify_sandbox(
                        &self.journal,
                        &self.digests,
                        &self.clock,
                        ledger,
                    )
                    .await
                })
            }
        }
    };
}
