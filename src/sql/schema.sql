CREATE TABLE IF NOT EXISTS users(
    id INT PRIMARY KEY,
    name TEXT  NOT NUll,
    balance INT NOT NULL DEFAULT 0 CHECK( balance >= 0)
);

CREATE UNIQUE INDEX IF NOT EXISTS users_name ON users (lower(name));

/*
Table users {
  id int [pk]
  name text [unique, not null]
  balance int [not null, default: 0]
  checks { `balance >= 0` }
  indexes { `lower(name)` [unique] }
}


Enum consensus_type {
  proof_of_work
  proof_of_stake
}

Table networks {
  id int [pk]
  label text [unique, not null]
  code text [unique, not null]
  consensus consensus_type [not null]
  created_at timestamp [not null]
  checks { `code ~ '^[A-Z]{2,6}$'` }
}

Table coins {
  id int [pk]
  label text [unique, not null]
  code text [unique, not null]
  price int [not null]
  is_delisted bool [not null, default: false]
  created_at timestamp [not null]
  network_id int [ref: > networks.id, not null, delete: 'restrict']
  checks {
    `price > 0`
    `code ~ '^[A-Z]{2,6}$'`
  }

}

Table coin_price_history {
  id int [pk]
  coin_id int [ref: > coins.id, not null, delete: 'restrict']
  old_price int [not null]
  replaced_at timestamp [not null]
  checks { `old_price > 0` }
}

Table user_coins {
  id int [pk]
  user_id int [ref: > users.id, not null, delete: 'cascade']
  coin_id int [ref: > coins.id, not null]
  amount int [not null]
  indexes { (user_id, coin_id) [unique] }
  checks { `amount > 0` }
}

Enum money_type {
  deposit
  withdraw
}

Table money_transactions {
  id int [pk]
  type money_type [not null]
  amount int [not null]
  created_at timestamp [not null]
  user_id int [ref: > users.id, not null, delete: 'restrict']
  checks { `amount > 0` }
}

Enum trade_type {
  buy
  sell
  buy_back
}

Table trade_transactions {
  id int [pk]
  type trade_type [not null]
  amount int [not null]
  token_price int [not null]
  created_at timestamp [not null]
  user_id int [ref: > users.id, not null, delete: 'restrict']
  coin_id int [ref: > coins.id, not null, delete: 'restrict']
  checks { 
    `amount > 0`
    `token_price > 0` 
  }
}
*/