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
    pub active_coin_count: i64,
    pub delisted_coin_count: i64,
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

#[derive(Debug, Clone)]
pub struct Coin {
    pub id: i64,
    pub code: String,
    pub label: String,
    pub network: String,
    pub active: bool,
    pub price: i64,
}

pub struct CoinHolding {
    pub user_id: i64,
    pub amount: i64,
}

pub struct TradeTransaction {
    pub trade_type: &'static str,
    pub user_id: i64,
    pub coin_id: i64,
    pub amount: i64,
    pub price: i64,
    pub total_cents: i64,
}
