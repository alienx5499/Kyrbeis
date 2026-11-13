use invoices::app::issue::{InvoiceId, issue_invoice};

use crate::support::fixtures::input;
use crate::support::spy::Spy;

/// Issues invoice `number` dated 2025-06-15 with quantity 3.
pub async fn issued(spy: &Spy, number: &str) -> InvoiceId {
    issue_invoice(spy, input(number, "2025-06-15", 3))
        .await
        .expect("issue")
}
