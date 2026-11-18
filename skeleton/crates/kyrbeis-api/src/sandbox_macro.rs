//! `impl_sandbox_part!` expands `SandboxPart` for one concrete struct, the
//! way `impl_backend!` does for the real side, so `Send` is checked on
//! concrete types. Reads come from `impl_ledger_reads!`. The struct needs the
//! fields `journal`, `digests`, `registry`, `tamper`, `clock` and `ids`.

#[macro_export]
macro_rules! impl_sandbox_part {
    ($part:ty) => {
        $crate::impl_ledger_reads!($part);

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
                    kyrbeis_sandbox::app::purge_expired_sandboxes(&self.registry, &self.clock).await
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
