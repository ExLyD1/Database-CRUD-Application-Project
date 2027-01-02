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

pub struct HistoryEntry {
    pub kind: String,
    pub balance_change_cents: i64,
    pub created_at: String,
}

pub struct HistoryFilter {
    pub kind: Option<MoneyOperation>,
    pub from: Option<String>,
    pub to: Option<String>,
}

pub struct PortfolioEntry {
    pub coin_code: String,
    pub network_code: String,
    pub amount: i64,
    pub price: i64,
    pub value_cents: i64,
}

pub struct Portfolio {
    pub balance_cents: i64,
    pub entries: Vec<PortfolioEntry>,
    pub total_cents: i64,
}
