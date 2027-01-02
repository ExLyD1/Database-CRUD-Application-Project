# CryptoSim Exchange: Documentation

A command-line crypto exchange simulation in Rust and PostgreSQL. This file is a short reference: what changed, how the database and the code are built, and who did what. The accepted requirements are in [Requirements.md](Requirements.md).

How to run: `docker compose up`, then `cargo run`. The app creates the tables itself when the database is empty.

## 1. Changes

Compared with the accepted requirements:

| Change                                                                                            | Why                                                                                          |
| ------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| The feature **Biggest profits and losses** is left out.                                           | The team shrank from 4 to 3 members (agreed with the lecturer by e-mail).                    |
| **Top coins by trading volume** has only two ordering criteria (volume, number of trades).        | Same reason.                                                                                 |
| Coin amounts and prices are stored as whole numbers times 10^8; EUR balances and totals in cents. | The `postgres` crate has no decimal type and `f64` loses precision. Whole numbers are exact. |

## 2. Database

### 2.1 ER diagram

![ER diagram](images/er-diagram.png)

_The diagram source is `images/er-diagram.mmd` (Mermaid)._

- **users** own coins (`user_coins`) and have two kinds of history: money movements (`money_transactions`: deposit, withdraw) and trades (`trade_transactions`: buy, sell, buy_back).
- **networks** host **coins**. A coin belongs to exactly one network.
- **coin_prices** is the price history of a coin. The current price is the row with the newest `valid_from`.
- A delisted coin keeps its row; `delisted_at` is set instead of deleting it, so old trades still point to it.
- Units: coin `amount` and `price` are whole numbers times 10^8 (8 decimals). `balance`, money `amount` and `total_cents` are cents.
- `trade_transactions.total_cents` is stored when the trade is made, so every report uses the same rounded value.

### 2.2 Integrity

| Rule                                                                      | Enforced by              | How                                                                                     |
| ------------------------------------------------------------------------- | ------------------------ | --------------------------------------------------------------------------------------- |
| Username is 3-20 letters, digits or `_`                                   | database and application | `CHECK(name ~ '^[A-Za-z0-9_]{3,20}$')`; the app checks first to show a friendly message |
| Usernames are unique ignoring case                                        | database                 | unique index on `lower(name)`                                                           |
| Balance is never negative                                                 | database and application | `CHECK(balance >= 0)`; the withdraw `UPDATE` also has `AND balance >= $1`               |
| Coin and network codes are 2-6 capital letters                            | database                 | `CHECK(code ~ '^[A-Z]{2,6}$')`                                                          |
| Names and codes of networks and coins are unique                          | database                 | `UNIQUE`                                                                                |
| Consensus type, money type, trade type have fixed values                  | database                 | enum types `consensus_type`, `money_type`, `trade_type`                                 |
| Amounts and prices are positive; trade totals are zero or more            | database                 | `CHECK(amount > 0)`, `CHECK(price > 0)`, `CHECK(total_cents >= 0)`                      |
| A user owns one row per coin                                              | database                 | unique index on `(user_id, coin_id)`; zero amounts are not stored (`amount > 0`)        |
| A coin has one price per moment                                           | database                 | `UNIQUE (coin_id, valid_from)`                                                          |
| A coin, network or history row cannot be deleted while others refer to it | database                 | `ON DELETE RESTRICT` on every foreign key except `user_coins.user_id`                   |
| Holdings disappear with their user                                        | database                 | `ON DELETE CASCADE` on `user_coins.user_id` (the app never deletes users)               |
| Delisted coins cannot be bought, sold or re-listed                        | application              | checked in the service before trading (`delisted_at IS NULL`)                           |
| Deposit or withdraw and its history row happen together                   | application              | one database transaction in the service layer                                           |
| Purchases round up, sales and buy-backs round down                        | application / SQL        | columns are `BIGINT`; the product is computed in SQL as a temporary `NUMERIC`, then `ceil` (buy) or `floor` (sell, buy-back)                                |

There are no triggers and no custom domains. Every rule above is a constraint or a transaction, which keeps the behaviour visible in `schema.sql`.

TODO(team): add the rules of your features (add network, add coin, set price, delist, buy, sell) as rows in the table above. Keep the rows "Delisted coins cannot be bought..." and "Purchases round up..." only if delist, buy and sell are merged; otherwise delete them.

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
    1. _Show balance_
    2. _Deposit_: amount in EUR with at most two decimals, for example `12.50`
    3. _Withdraw_: same format; fails if the balance is too small
    4. _History_: choose deposits, withdrawals or both; optional dates `YYYY-MM-DD` (Enter for no limit)
    5. _Portfolio_: coins, network, amount, price, value, balance and total
- **Admin:** TODO(team)
- **Analyst:** TODO(team)

Easter egg: TODO(team) (the lecturer likes one).

## 4. Teamwork

### 4.1 Who did what

| Member                      | Done                                                                                                                                                                                    |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Oleksandr (`ExLyD1_qq`)     | requirements draft, project set-up (Cargo, Docker, layered skeleton), database schema, `AppError` and connection, `initialize_db`, input helpers, accounts (register, pick account), deposit and withdraw, transaction history, portfolio, this documentation |
| Aktan Beishekeev            | admin features: add and list networks, add coin, list and search coins, set price, delist coin with buy-backs; code review of the account and money pull requests |
| Count3rzz                   | buying coins: first part of the repository code (`repository/trading.rs`, branch `feat/buy-coin`, not merged yet) |
| Not done                    | selling coins, analyst reports (top coins, top gainers and losers) |

The git history shows two names for Oleksandr: `ExLyD1_qq` (commits) and `Oleksandr Yakhnii` (merge commits made on GitHub). It is the same person. TODO(team): update this table when buy, sell and the analyst features are merged.

### 4.2 Lessons learned

**Oleksandr (accounts, money, history, portfolio)**

- **Rust was the hardest part at the start.** I had never used it in a real project, and checks like these were not covered in the imperative programming course, so the set-up took longer than the features.
- **Every function that can fail returns a `Result`.** I never did this in TypeScript. It forces a decision for each error (show it to the user, or pass it up) instead of finding the problem in production.
- **Transactions are about where they live.** A deposit writes two things: the balance and the history row. My first version committed the balance and wrote the history afterwards, so a failure in between would have left money without a record. The fix was to let the service layer open the transaction and pass it to the repository functions. A transaction that is dropped without `commit` is rolled back automatically.
- **Isolation levels matter only when one operation reads more than once.** The portfolio reads the balance and the coins in two queries. With the default level, a trade committing between them gives a total that was never true. `REPEATABLE READ` gives both queries one snapshot. Single-statement changes, like the withdraw `UPDATE ... AND balance >= $1`, do not need it. I explained the effect with a timeline; I did not stress-test it with parallel sessions.
- **SQL:** I improved my SQL, especially `JOIN LATERAL`, optional filters (`$1 IS NULL OR ...`) and doing money arithmetic in `NUMERIC`.
- **Repeated UI code (menus, table printing) was written with an AI assistant to save time.** The SQL and the structure of the layers were written and reviewed by me.

**Team**

- **Agree on the structure before anyone writes code.** In code review I found business logic in the repository layer and different ways of handling errors in different files. The lecturer asks for a consistent style, and three styles in one project cost more time to fix than a one-page rule would have. Next time: write down the layers and the error style first, and merge a small skeleton before the features.
- **GitHub pull requests worked well for review.** One review comment found a real bug (the wrong message when two withdrawals run at the same time).
- **Splitting by end-to-end features worked best.** Each of us could finish and show a whole feature without waiting for someone else.
- **Communication needed direct pings in the chat,** because messages in the pull requests were not enough.

**Teammates:** TODO(team) one short paragraph each.
