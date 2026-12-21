-- Units: coin amounts and prices are whole numbers x 10^8 (8 decimals); balances and totals are in cents.

CREATE TABLE users (
  id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  name TEXT NOT NULL CHECK(name ~ '^[A-Za-z0-9_]{3,20}$'),
  balance BIGINT NOT NULL DEFAULT 0 CHECK(balance >= 0)
);

CREATE UNIQUE INDEX users_lower_name_key ON users (lower(name));

CREATE TYPE consensus_type AS ENUM ('proof_of_work', 'proof_of_stake');

CREATE TABLE networks (
  id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  label TEXT UNIQUE NOT NULL,
  code TEXT UNIQUE NOT NULL CHECK(code ~ '^[A-Z]{2,6}$'),
  consensus consensus_type NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE coins (
  id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  label TEXT UNIQUE NOT NULL,
  code TEXT UNIQUE NOT NULL CHECK(code ~ '^[A-Z]{2,6}$'),
  delisted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  network_id BIGINT REFERENCES networks(id) ON DELETE RESTRICT NOT NULL
);

CREATE TABLE user_coins (
  id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  amount BIGINT NOT NULL CHECK(amount > 0),
  user_id BIGINT REFERENCES users(id) ON DELETE CASCADE NOT NULL,
  coin_id BIGINT REFERENCES coins(id) ON DELETE RESTRICT NOT NULL
);

CREATE UNIQUE INDEX user_coins_user_id_coin_id_key ON user_coins (user_id, coin_id);

CREATE TABLE coin_prices (
  id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  price BIGINT NOT NULL CHECK(price > 0),
  valid_from TIMESTAMPTZ NOT NULL DEFAULT now(),
  coin_id BIGINT REFERENCES coins(id) ON DELETE RESTRICT NOT NULL,
  UNIQUE (coin_id, valid_from)
);

CREATE TYPE money_type AS ENUM ('deposit', 'withdraw');

CREATE TABLE money_transactions (
  id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  type money_type NOT NULL,
  amount BIGINT NOT NULL CHECK(amount > 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  user_id BIGINT REFERENCES users(id) ON DELETE RESTRICT NOT NULL
);

CREATE INDEX money_transactions_user_id_created_at_idx ON money_transactions (user_id, created_at DESC);

CREATE TYPE trade_type AS ENUM ('buy', 'sell', 'buy_back');

-- we use total_cents because it is better to have one calculation formula while inserting value, rather than every time repeat it when reading value
CREATE TABLE trade_transactions (
  id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  type trade_type NOT NULL,
  amount BIGINT NOT NULL CHECK(amount > 0),
  price BIGINT NOT NULL CHECK(price > 0),
  total_cents BIGINT NOT NULL CHECK(total_cents >= 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  user_id BIGINT REFERENCES users(id) ON DELETE RESTRICT NOT NULL,
  coin_id BIGINT REFERENCES coins(id) ON DELETE RESTRICT NOT NULL
);

CREATE INDEX trade_transactions_user_id_created_at_idx ON trade_transactions (user_id, created_at DESC);

CREATE INDEX trade_transactions_coin_id_created_at_idx ON trade_transactions (coin_id, created_at);
