#[derive(Debug)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub balance: i64,
}

pub enum ConsensusType {
    ProofOfWork,
    ProofOfStake,
}

pub struct Network {
    pub id: i64,
    pub label: String,
    pub code: String,
    pub consensus: ConsensusType,
    pub created_at: String,
}

pub enum MoneyOperation {
    Deposit,
    Withdraw
}

impl MoneyOperation {
    pub fn as_str(&self) -> &'static str {
        match self {
            MoneyOperation::Deposit => "deposit",
            MoneyOperation::Withdraw => "withdraw",
        }
    }
}