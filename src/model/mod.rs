struct User {
    id: i64,
    name: String,
    balance: i64,
}

enum ConsensusType {
    ProofOfWork,
    ProofOfStake,
}

struct Network {
    id: i64,
    label: String,
    code: String,
    consensus: ConsensusType,
    created_at: String,
}