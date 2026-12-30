//! Which invoices a customer's payment settles.

#[derive(Debug, Clone, PartialEq)]
pub struct Invoice {
    pub id: u32,
    pub due: u32,
    pub owed: i64,
    pub fees: i64,
    pub disputed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Share {
    pub id: u32,
    pub fees: i64,
    pub owed: i64,
}

/// Shares a payment out, and gives back what's left over as credit.
///
/// The invoice due first is paid first, and of two due the same day, the one with the lower id. An
/// invoice's fees are paid before what it's owed. A disputed invoice gets nothing, unless it's the
/// only one there is. An invoice that gets nothing isn't in the answer.
pub fn allocate(payment: i64, invoices: &[Invoice]) -> (Vec<Share>, i64) {
    let mut open: Vec<&Invoice> = invoices.iter().filter(|i| !i.disputed || invoices.len() == 1).collect();
    open.sort_by_key(|i| (i.due, i.id));
    let mut left = payment.max(0);
    let mut shares = Vec::new();
    for invoice in open {
        let fees = left.min(invoice.fees);
        left -= fees;
        let owed = left.min(invoice.owed);
        left -= owed;
        if fees + owed > 0 {
            shares.push(Share { id: invoice.id, fees, owed });
        }
    }
    (shares, left)
}
