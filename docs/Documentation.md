# CryptoSim Exchange: Documentation

A command-line crypto exchange simulation in Rust and PostgreSQL. This file is a short reference: what changed, how the database and the code are built, and who did what. The accepted requirements are in [Requirements.md](Requirements.md).

How to run: `docker compose up`, then `cargo run`. The app creates the tables itself when the database is empty.

<!--
DRAFT NOTES (delete before submitting)
- Parts marked TODO(you) need your own words: the lecturer asks about decisions and lessons.
- Parts marked TODO(team) belong to the teammates' features; they fill them in.
- Rule of thumb for every sentence: does the lecturer need it to understand or to grade? If not, delete it.
-->

## 1. Changes

Compared with the accepted requirements:

| Change | Why |
|---|---|
| The feature **Biggest profits and losses** is left out. | The team shrank from 4 to 3 members (agreed with the lecturer by e-mail). |
| **Top coins by trading volume** has only two ordering criteria (volume, number of trades). | Same reason. |
| Coin amounts and prices are stored as whole numbers times 10^8; EUR balances and totals in cents. | The `postgres` crate has no decimal type and `f64` loses precision. Whole numbers are exact. |

TODO(you): add any other change that happened while coding (for example, a rule you clarified).

## 2. Database

### 2.1 ER diagram

![ER diagram](images/er-diagram.png)

*The diagram source is `images/er-diagram.mmd` (Mermaid).*

- **users** own coins (`user_coins`) and have two kinds of history: money movements (`money_transactions`: deposit, withdraw) and trades (`trade_transactions`: buy, sell, buy_back).
- **networks** host **coins**. A coin belongs to exactly one network.
- **coin_prices** is the price history of a coin. The current price is the row with the newest `valid_from`.
- A delisted coin keeps its row; `delisted_at` is set instead of deleting it, so old trades still point to it.
- Units: coin `amount` and `price` are whole numbers times 10^8 (8 decimals). `balance`, money `amount` and `total_cents` are cents.
- `trade_transactions.total_cents` is stored when the trade is made, so every report uses the same rounded value.

### 2.2 Integrity

| Rule | Enforced by | How |
|---|---|---|
| Username is 3-20 letters, digits or `_` | database and application | `CHECK(name ~ '^[A-Za-z0-9_]{3,20}$')`; the app checks first to show a friendly message |
| Usernames are unique ignoring case | database | unique index on `lower(name)` |
| Balance is never negative | database and application | `CHECK(balance >= 0)`; the withdraw `UPDATE` also has `AND balance >= $1` |
| Coin and network codes are 2-6 capital letters | database | `CHECK(code ~ '^[A-Z]{2,6}$')` |
| Names and codes of networks and coins are unique | database | `UNIQUE` |
| Consensus type, money type, trade type have fixed values | database | enum types `consensus_type`, `money_type`, `trade_type` |
| Amounts, prices and totals are positive | database | `CHECK(amount > 0)`, `CHECK(price > 0)`, `CHECK(total_cents >= 0)` |
| A user owns one row per coin | database | unique index on `(user_id, coin_id)`; zero amounts are not stored (`amount > 0`) |
| A coin has one price per moment | database | `UNIQUE (coin_id, valid_from)` |
| A coin, network or history row cannot be deleted while others refer to it | database | `ON DELETE RESTRICT` on every foreign key except `user_coins.user_id` |
| Holdings disappear with their user | database | `ON DELETE CASCADE` on `user_coins.user_id` (the app never deletes users) |
| Delisted coins cannot be bought, sold or re-listed | application | checked in the service before trading (`delisted_at IS NULL`) |
| Deposit or withdraw and its history row happen together | application | one database transaction in the service layer |
| Purchases round up, sales and buy-backs round down | application / SQL | calculated with `NUMERIC` in SQL, then `ceil` or `floor` |

There are no triggers and no custom domains. Every rule above is a constraint or a transaction, which keeps the behaviour visible in `schema.sql`.

TODO(team): add the rules of your features (add network, add coin, set price, delist, buy, sell) as rows in the table above.

### 2.3 Other notes

- Dates use `TIMESTAMPTZ`. The app sets the session time zone to UTC+1 without daylight saving (`SET TIME ZONE 'Etc/GMT-1'`), as the requirements say.
- Indexes on `(user_id, created_at DESC)` serve the history lists; `(coin_id, created_at)` serves the analyst reports.
- The initial data is in `src/sql/seed.sql`. The app sends `schema.sql` and `seed.sql` verbatim only when the database is empty.

## 3. Application

### 3.1 Structure

```
src/
  main.rs            start-up only: connect, initialize, open the main menu
  db.rs              connection and session settings
  initialize_db.rs   sends schema.sql and seed.sql to an empty database
  error.rs           one error type for the whole app
  model/             plain structs (User, PortfolioEntry, ...)
  repository/        SQL only, one file per topic
  service/           rules, validation, transactions
  ui/                menus and input, no SQL
  sql/               schema.sql, seed.sql
```

Layers only call downwards: `ui` calls `service`, `service` calls `repository`.

- **repository** functions take `&mut impl GenericClient`, so the same function works inside or outside a transaction.
- **service** functions open the transaction and commit it, so a business operation is atomic.
- **Errors:** one `AppError` enum with friendly `Display` texts. User mistakes (bad input, not enough money) are printed and the menu continues. Only real failures (lost connection) go up and end the program with a message. There is no `unwrap`, `expect`, `panic!` or `?` in `main`.
- **SQL** always uses parameters (`$1`, `$2`), never string concatenation.

### 3.2 Integrity in the application

The application takes responsibility where a constraint cannot express the rule or the user needs a clear message:

- **Money input** (`parse_eur`): digits with at most two decimals, rejects zero, negatives and values that overflow `i64`.
- **Deposit and withdraw:** the balance update and the history row are one transaction. The withdraw `UPDATE` carries `AND balance >= $1`, so two parallel withdrawals cannot make the balance negative. If it changes no row, the service checks whether the account exists, so the user sees "insufficient money" and not "user not found".
- **History filters:** dates must look like `YYYY-MM-DD`; the database rejects impossible dates such as 2026-02-31, and the error is shown as a normal input mistake. `from` must not be after `to`.
- **Portfolio:** the balance and the coin list are read in one `REPEATABLE READ`, read-only transaction. Both reads see the same snapshot, so a trade that commits between them cannot produce a total that was never true. Sums use `checked_add`, so an overflow is an error, not a crash.
- **Value of coins:** `amount * price` is calculated in SQL with `NUMERIC`, because it would overflow `i64` in Rust.

TODO(team): add what your features protect (delist and buy at the same time, rounding, buy-backs in one transaction).

### 3.3 User manual

Start: `docker compose up`, then `cargo run`. Choose a role.

- **User:** pick an account from the list or create one (no passwords). Then:
  1. *Show balance*
  2. *Deposit*: amount in EUR with at most two decimals, for example `12.50`
  3. *Withdraw*: same format; fails if the balance is too small
  4. *History*: choose deposits, withdrawals or both; optional dates `YYYY-MM-DD` (Enter for no limit)
  5. *Portfolio*: coins, network, amount, price, value, balance and total
- **Admin:** TODO(team)
- **Analyst:** TODO(team)

Easter egg: TODO(team) (the lecturer likes one).

## 4. Teamwork

### 4.1 Who did what

| Member | Done |
|---|---|
| TODO(you) Oleksandr | project set-up and architecture, database schema, error handling, accounts (register, pick account), deposit and withdraw, transaction history, portfolio, documentation of these parts |
| TODO(team) Aktan Beishekeev | networks, coins, prices, delisting (admin) |
| TODO(team) | buying and selling, analyst reports |

TODO(you): check this table against the real git history (`git shortlog -sn`) and fix it. Be honest; the lecturer will ask each member.

### 4.2 Lessons learned

TODO(you): 4-6 honest sentences each. Ideas to start from:
- What took the most time? (for example: Rust syntax, the transaction between layers, money units)
- What did you learn about transactions and isolation levels?
- What would you do differently? (for example: agree the schema and the error type on day one)
- What worked in the teamwork, and what did not?

TODO(team): one short paragraph per member.
