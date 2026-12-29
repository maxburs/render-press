# Money in data

## Sources

1 = values; 2 = names; 3 = separate column/field; 4 = external metadata; 5 = nowhere. `seen` = fetched data; `docs` = documentation/schema/example, not an authenticated export. Bank fixtures are marked.

| Dataset/API/format | URL | Where | Exact names and sample values | Evidence |
|---|---|---|---|---|
| Stripe balance report | [schema](https://docs.stripe.com/reports/report-types/balance) | 3 | `currency` defines `gross`, `fee`, `net`; `customer_facing_currency` defines `customer_facing_amount`; ISO examples `USD`, `JPY` | docs |
| Stripe Charges API | [object](https://docs.stripe.com/api/charges/object); [amount rules](https://docs.stripe.com/currencies) | 3 | `currency`: `"usd"`; `amount`: `1099`; `1000` = 10 USD, `10` = 10 JPY | docs |
| Stripe Prices API | [object](https://docs.stripe.com/api/prices/object) | 3 | `currency`: `"usd"`; `unit_amount`: `1000`; `billing_scheme`: `"per_unit"` | docs |
| PayPal Activity Download | [schema](https://developer.paypal.com/reports/activity-download.md) | 3 | `Currency`: mandatory, never blank; `Gross`, `Fee`, `Net`: localized; `USD`, `EUR` [code list](https://developer.paypal.com/reports/reference/supported-currencies.md) | docs |
| PayPal Transaction Detail SFTP | [schema](https://developer.paypal.com/reports/transaction-detail.md) | 3 | `gross_transaction_currency`, `fee_currency` (blank allowed); `gross_transaction_amount`, `fee_amount`; `10000` means both 100 yen and $100.00; `CR`, `DR` | docs |
| Plaid Transactions | [schema](https://plaid.com/docs/api/products/transactions/index.html.md) | 3 | `iso_currency_code` / `unofficial_currency_code` mutually exclusive; `amount` is in that currency; `null`, `positive`, `negative` are documented | docs |
| YNAB API | [data formats](https://api.ynab.com/#data-formats); [schema](https://api.ynab.com/papi/open_api_spec.yaml) | 1, 4 | `amount`: `123930`, `-220`; `amount_formatted`: `$123.93`, `€4.924,34`; `amount_currency` decimal; plan `currency_format.iso_code` | docs |
| YNAB file import | [guide](https://support.ynab.com/en_us/file-based-import-a-guide-Bkj4Sszyo.md) | 2, 4, 5 | Maps `Date`, `Payee`, `Memo`, `Outflow`, `Inflow`; no currency mapping; field labels `“Outflow”`, `“Inflow”` shown | docs |
| Monzo CSV fixture | [CSV](https://raw.githubusercontent.com/bank2ynab/bank2ynab/develop/test/test-data/MonzoDataExport_February2018_2018-02-26_174335.csv); [API](https://docs.monzo.com/) | 3 | `amount` `-10`, `currency` `GBP`, `local_amount` `-10`, `local_currency` `GBP`; API says minor units | seen |
| KBC Mastercard fixture | [CSV](https://raw.githubusercontent.com/bank2ynab/bank2ynab/develop/test/test-data/export_KBC-Mastercard%20Business%20Essential_20200204_1604.csv) | 2, 3 | `munt`: `EUR`; `bedrag`: `-16,52`, `35,77`; `bedrag in EUR`: `-16,52`; `koers`: `1` | seen |
| mBank Poland fixture | [CSV](https://raw.githubusercontent.com/bank2ynab/bank2ynab/develop/test/test-data/Lista_operacji_20240920_012205.csv) | 3 | `Waluta`: `PLN`; `Kwota operacji`: `200,00`, `-82,48` | seen |
| OCBC Singapore fixture | [CSV](https://raw.githubusercontent.com/bank2ynab/bank2ynab/develop/test/test-data/TransactionHistory_20180418043121.csv) | 1, 2 | `Withdrawals (SGD)`, `Deposits (SGD)`; `6.66`, `66.66`; description: `FOR: 6.66 SGD` | seen |
| bunq fixture | [CSV](https://raw.githubusercontent.com/bank2ynab/bank2ynab/develop/test/test-data/2019-03-02_11-50-46_bunq-statement.csv) | 1, 5 | `Amount`: `-8,78`, `-7,08`; no currency field; `Description`: `9.95 USD`, `8.03 USD`, plus `1 USD = 0.88241 EUR` | seen |
| Yahoo Finance chart API | [AAPL response](https://query1.finance.yahoo.com/v8/finance/chart/AAPL?range=5d&interval=1d); [CSV download guide](https://help.yahoo.com/kb/SLN2311.html) | 4 | `meta.currency`: `"USD"`, `meta.symbol`: `"AAPL"`; `open`: `336.20001220703125`, `close`: `342.010009765625`; CSV download is Gold-gated | seen API; docs CSV |
| Plotly Apple stock CSV | [CSV](https://raw.githubusercontent.com/plotly/datasets/master/finance-charts-apple.csv) | 2, 5 | `AAPL.Open`: `127.489998`; `AAPL.Close`: `127.830002`; `AAPL.Volume`: `63152400`; ticker in names, currency absent | seen |
| CoinGecko Bitcoin history page | [HTML; CSV/XLS links](https://www.coingecko.com/en/coins/bitcoin/historical_data) | 1, 2 | `Close`: `$49,238`, `$49,303`; `Market Cap`: `$992,196,086,477`; `Volume`: `$16,048,582,445`; `N/A`; HTML, not CSV | seen |
| CoinGecko market-chart API | [response](https://api.coingecko.com/api/v3/coins/bitcoin/market_chart?vs_currency=usd&days=2); [schema](https://docs.coingecko.com/reference/coins-id-market-chart) | 4 | `prices`: `49303.161768484984`, `49214.04503819116`; `market_caps`, `total_volumes`; query `vs_currency=usd` is not in response | seen |
| CoinMetrics BTC CSV | [CSV](https://raw.githubusercontent.com/coinmetrics/data/master/csv/btc.csv) | 2 | `PriceBTC`: `1`; `PriceUSD`, `CapMrktCurUSD`, `FlowInExUSD`, `SplyExNtv`, `ReferenceRateETH`, `ReferenceRateEUR`; early `PriceUSD` blank | seen |
| IRS exchange-rate table | [table](https://www.irs.gov/individuals/international-taxpayers/yearly-average-currency-exchange-rates) | 3, 4 | `Country`, `Currency`: `Dollar`, `Yen`; `2025`: `149.632` for Japan; currency units per USD explained above | seen |
| SIX ISO 4217 list | [official XML](https://www.six-group.com/dam/download/financial-information/data-center/iso-currrency/lists/list-one.xml) | 3 | `Ccy`: `USD`, `EUR`; `CcyMnrUnts`: `2`; `CcyNm`: `US Dollar`, `Euro` | seen |

## Unit columns

Explicit names: `currency`, `Currency`, `local_currency`, `customer_facing_currency`, `gross_transaction_currency`, `fee_currency`, `iso_currency_code`, `unofficial_currency_code`, `munt`, `Waluta`, `Ccy`. IRS `Currency` holds words and needs `Country`: `Dollar` repeats. Nested: `currency_format.iso_code`, `meta.currency`. None used `unit`. `amount`/`local_amount` differ; `gross`/`fee` can have different denominations; Plaid `balance` has separate currency. Don't assign `currency` to every numeric field or mix currencies without conversion. If `currency` and `unit` coexist, use explicit currency for money and unit for physical metrics.

## False positives

- `currency`/`Currency` merits a named exception; arbitrary `USD`/`EUR` strings don't prove unit columns. ISO codes are 3 letters; casing varies: Stripe `usd`, PayPal `USD`, CoinGecko `usd`. Avoid case-insensitive substring matching: `TWD` is Taiwan dollar, not `TW` + `d`; `MWK` is Malawi kwacha, not `mW` + `k`; `XCD` is East Caribbean dollar, not `cd`. CoinGecko `symbol: btc` is the priced asset; `BTC` can also be a target currency. `AAPL` is a ticker.
- `munt`/`Waluta` are currency columns; `koers` is an exchange rate. IRS `Currency` alone does not disambiguate dollar/peso/krone. Stripe `unit_amount` is money, not a unit; `billing_scheme: "per_unit"` is not a currency.

## Temperatures

None in this slice; no temperature names or differences observed. `High`/`Low` in stock data are prices, not temperatures.

## Surprises

- `$1,200` is the prompt's example; `$49,238` was seen in CoinGecko HTML, not CSV. `$` alone is ambiguous (USD, CAD, SGD); `€4.924,34` is locale-sensitive. Don't infer country or separators from symbols; codes don't imply scale.
- YNAB: 1,000 milliunits = one currency unit; Stripe API `1000` = 10 USD, `10` = 10 JPY; PayPal SFTP `10000` = $100.00 **or** 100 yen. Monzo `-10 GBP` is 10 pennies. Stripe balance reports use major units.
- CoinGecko target currencies include fiat and crypto; website also offers `XAG`/`XAU` (silver/gold troy ounce), `BITS`/`SATS`. CoinMetrics distinguishes `Ntv` (native asset) from `USD`/`ETH`/`EUR`. Stock/crypto CSVs often omit currency; don't infer USD from tickers.
