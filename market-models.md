# Market model: team vote

Lecturer: _"Delisted coins can be sold, but who buys them if buying is forbidden?"_
→ We must decide who is on the other side of every trade. Revised spec due **12 Dec, 08:00**.

## Part 1: What to learn first (~10 min)

- **Counterparty**: the other side of a trade
- **Order book**: buyers and sellers post orders, and the exchange matches them (Binance, Kraken)
- **Dealer / market maker**: one party buys and sells at its own prices (an airport exchange booth, Binance "Convert")
- **Liquidity**: how much is available to trade
- **Liquidity pool**: a box of coins + EUR that users trade with. `price = EUR / coins` (Uniswap)
- **Constant product**: `coins × EUR` stays the same after every trade, so buying raises the price and selling lowers it (Uniswap)
- **Slippage**: you pay more than the shown price, because your own trade moves the price
- **Delisting**: the exchange stops trading a coin (Binance delists coins regularly)
- **Rug pull**: the pool owner takes all the money out, and the coins become worthless
- **Bank run**: everyone sells at once; early sellers get a good price, late sellers get little

## Part 2: Models

**A: Unlimited dealer** (like Binance Convert)

- Exchange has unlimited coins + EUR. Admin sets prices.
- Delist: exchange buys back all coins at the last price.
- DB: almost unchanged.

**B: Limited dealer**

- Like A, but the exchange has a limited coin stock + EUR reserve. A trade fails if the exchange doesn't have enough.
- Delist: buy-back is allowed only if the reserve covers it.
- DB: + `exchange` table (EUR reserve) + coin stock. One new admin feature.

**C: Liquidity pool** (like Uniswap)

- Each coin has a pool. Trades move the price by the formula. Admin creates the pool when listing the coin and no longer sets prices.
- Delist:
    - **C1**: sell-only, the pool keeps buying at a falling price
    - **C2**: pool closed, coins worth €0
- DB: + `pools` table. The `prices` table disappears, because price history comes from `trades`.

## Part 3: Comparison

|                 | A                    | B                  | C       |
| --------------- | -------------------- | ------------------ | ------- |
| Counterparty    | Exchange (unlimited) | Exchange (limited) | Pool    |
| Price set by    | Admin                | Admin              | Formula |
| Money conserved | No                   | Yes                | Yes     |
| Spec changes    | Small                | Medium             | Big     |
| Deadline risk   | Low                  | Medium             | High    |
| Interesting     | Basic                | OK                 | Very    |
