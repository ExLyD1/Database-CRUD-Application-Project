# CryptoSim Exchange

The proposed application aims to simulate a cryptocurrency exchange, where users buy and sell coins for EUR at prices set by the administrator, and derive statistics based on the trades.

The exchange itself is the other side of every trade: users buy from it and sell to it, never from or to each other. It is assumed to always have enough coins and EUR, similar to a currency exchange office that trades at its own listed rates. Therefore every valid order is executed immediately, and trades by users do not move the prices.

# Features

## Managing the market (Admin interactions)

### Networks

---

**Add network**

The admin can register a new blockchain network with its name, short code and consensus type.

- The code must be 2 to 6 uppercase letters.
- Two networks with the same name or code cannot exist.
- The consensus type (the way the network agrees on transactions) must be either Proof of Work or Proof of Stake.
- A network cannot be deleted, because coins and past trades refer to it. If a network stops working, the admin delists its coins instead.
- Technical details of the network (blocks, network fees, wallets) will not be considered.

---

**List networks**

The admin can list all networks.

- For each network the code, the name, the consensus type, the number of active coins and the number of delisted coins on it should be shown.
- Networks without any coins should also be listed.
- The list is ordered by name.

---

### Coins

---

**Add coin**

The admin can register a new coin with its symbol, name, network and initial price.

- Symbols must be 2 to 6 uppercase letters.
- Two coins with the same symbol or the same name cannot exist.
- The network must be selected from the existing list of networks.
- Each coin belongs to exactly one network. A coin existing on several networks will not be considered.
- The initial price must be positive, with at most 8 decimal places, and is given in EUR.
- The initial price is recorded as the coin's first price, valid from the moment the coin is added.
- A newly added coin is active and can be traded immediately.

---

**Delist coin**

The admin can delist a coin that should no longer be traded.

- At the moment of delisting, the exchange buys back the coin from every user who owns it, at its last price.
- Each owner receives the amount they own multiplied by that price, rounded down to 2 decimal places, on their EUR balance.
- Every buy-back is recorded in the owner's transaction history.
- Delisting and all its buy-backs happen together: if any part fails, nothing changes.
- A delisted coin cannot be bought or sold, and no user owns it anymore.
- A delisted coin cannot be listed again.
- An already delisted coin cannot be delisted.

---

**List and search coins**

The admin can list coins, optionally filtered by a search string.

- If a search string is given, only coins whose symbol or name includes it as a substring are listed, ignoring upper/lower case.
- The admin can restrict the list to one network, and to only active or only delisted coins.
- For each listed coin the symbol, name, network, current price (for delisted coins the last price) and whether it is active or delisted should be shown.

---

### Prices

---

**Set price**

The admin can set a new price for an active coin.

- The admin should be able to select the coin with searching from the active coins.
- The price must be positive, with at most 8 decimal places, and given in EUR.
- The new price is valid from the moment it is set until the next price is set.
- Prices of delisted coins cannot be changed.
- The application will not consider real markets, the price is whatever the admin enters.
- Prices change only when the admin sets them.
- The application will not consider different time zones, everything will be in UTC+1, without daylight saving time.

---

## Trading (User interactions)

### Account

---

**Register**

A person can create a user account with a username.

- The username must be 3 to 20 characters long and may contain only letters, digits and underscores.
- Two users with the same username cannot exist, ignoring upper/lower case.
- A new account starts with zero EUR balance and no coins.
- There is no login and no passwords. After starting the application, the person picks their account from the list of registered users and acts as that user.

---

**Deposit EUR**

A user can add money to their balance.

- The amount must be positive, with at most 2 decimal places.
- The payment itself is not simulated, a valid deposit always succeeds.
- Every deposit is recorded with its date & time.

---

**Withdraw EUR**

A user can take money out of their balance.

- The amount must be positive, with at most 2 decimal places.
- The amount must not be more than the current balance, otherwise the withdrawal fails and nothing changes.
- Every withdrawal is recorded with its date & time.

---

### Trading

---

**Buy coin**

A user can buy a given amount of an active coin at its current price.

- The user should be able to select the coin with searching from the active coins.
- The amount must be positive and may be fractional, with at most 8 decimal places.
- The total cost is the amount multiplied by the current price, rounded up to 2 decimal places. If it is more than the user's EUR balance, the purchase fails.
- The price used is stored with the purchase, so later price changes do not affect it.
- There are no fees.

---

**Sell coin**

A user can sell a given amount of a coin they own at its current price.

- The amount must be positive and at most the amount the user owns, otherwise the sale fails.
- The amount multiplied by the current price, rounded down to 2 decimal places, is added to the user's EUR balance.
- The price used is stored with the sale.
- There are no fees.

---

### Overview

---

**View portfolio**

A user can see which coins they currently own and how much they are worth.

- For each owned coin the network, the amount, the current price and the current value in EUR (rounded down to 2 decimal places) should be shown.
- Coins the user no longer owns should not appear.
- The EUR balance and the total value of all coins plus the EUR balance should also be shown.

---

**View transaction history**

A user can list everything that has happened on their account.

- Deposits, withdrawals, purchases, sales and buy-backs are all listed, newest first.
- Each entry shows the date & time, the type, the coin and amount (for purchases, sales and buy-backs), the price used, and the change of the EUR balance.
- The user can restrict the list to a period or to one type of transaction.

---

## Analysis (Analyst interactions)

A period is given by a start date and an end date, and includes both days completely.

---

**Top coins by trading volume**

The analyst can list the top 5 most traded coins or networks within a given period.

- The volume of a coin is the total EUR value of all its purchases and sales in the period. The volume of a network is the sum of the volumes of its coins.
- Buy-backs caused by delisting are not counted, because the users did not choose to trade.
- The analyst chooses whether coins or networks are listed.
- There are three ordering criteria: by volume, by number of trades, or by number of different users who traded. Ties are ordered by name.
- The analyst can restrict the analysis to purchases only or to sales only.
- For each listed item the name, the volume, the number of trades and the number of different users should be shown. A user who traded several coins of a network is counted once for that network.
- Delisted coins are also included if they were traded in the period.

---

**Top gainers and losers**

The analyst can list the 5 coins whose price rose the most and the 5 coins whose price fell the most within a given period.

- The change of a coin is the difference between its price at the end and at the start of the period, in percent of the starting price.
- The price of a coin at a given moment is the last price set for it before or at that moment.
- If a coin was added during the period, its initial price is used as the starting price.
- Coins added after the period or delisted before it are not considered.
- A coin can appear among the gainers only if its price went up, and among the losers only if it went down.
- The analyst can restrict the analysis to a single network.
- For each listed coin the symbol, the network, the starting price, the ending price and the change in percent should be shown.
- Only prices set by the admin are considered, trades by users do not affect the result.

---

**Biggest profits and losses**

The analyst can list the 5 users with the highest and the 5 users with the lowest realized profit.

- The realized profit of a sale or buy-back is the money received minus what the sold coins cost the user.
- The cost of a sold coin is the average price the user paid for the coins they held at that moment. Each purchase updates this average: (amount held × old average + EUR paid) / (amount held + amount bought). Selling does not change it, and after a user holds none of the coin, the next purchase starts a new average.
- The realized profit of a user is the sum of the realized profits of all their sales and buy-backs.
- The analyst can restrict the analysis to one coin and/or to a period (only sales and buy-backs within the period count).
- A user appears among the highest only with a profit above zero, and among the lowest only with a profit below zero.
- Users who have no sales or buy-backs are not listed.
- For each listed user the username, the realized profit and the number of sales (including buy-backs) should be shown.
- Coins that are still held (unrealized profit) are not considered.
