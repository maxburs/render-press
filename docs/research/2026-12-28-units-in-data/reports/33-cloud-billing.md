# Cloud cost and usage exports

## Sources

`seen` = published example response/table actually fetched; `docs` = official schema/field documentation. Sample values are quoted exactly; prose examples are identified. No authenticated account data was accessed.

| Dataset/API/format | Where | Exact field(s) | Sample values | Evidence |
|---|---|---|---|---|
| [AWS legacy CUR pricing](https://docs.aws.amazon.com/cur/latest/userguide/pricing-columns.html) | 3 | `pricing/unit` | `hours` (prose, not literal; no second value published) | **docs** |
| [AWS CUR 2.0 pricing](https://docs.aws.amazon.com/cur/latest/userguide/table-dictionary-cur2-pricing.html) | 3 | `pricing_unit` | `hours` (prose; no second literal) | **docs** |
| [AWS legacy CUR line items](https://docs.aws.amazon.com/cur/latest/userguide/Lineitem-columns.html) | 3, 4 | `lineItem/UsageAmount`, `lineItem/UsageType` | `0`, `USW2-BoxUsage:m2.2xlarge`, `S3PrefixTimedStorage-Byte` | **docs** |
| [AWS CUR Savings Plans examples](https://docs.aws.amazon.com/cur/latest/userguide/cur-sp.html) | 1, 3 | `lineItem/UsageAmount`, `lineItem/LineItemDescription` | `1`, `0.5`, `$0.0052 per On Demand Linux t3.nano Instance Hour` | **seen** |
| [AWS CUR split allocation](https://docs.aws.amazon.com/cur/latest/userguide/split-line-item-columns.html) | 3, 4 | `splitLineItem/ActualUsage`, `splitLineItem/SplitUsage`; `lineItem/UsageType` supplies unit | `0.1`, `1.3`, `GB-Mo` (last is prose for S3) | **docs** |
| [AWS CUR product attributes](https://docs.aws.amazon.com/cur/latest/userguide/product-columns.html) | 1, 2, 3 | `product/pricingUnit`, `product/clockspeed`, `product/maxThroughputvolume`, `product/storage` | `2.4 GHz`, `500 MiB/s`, `60GB`; product pricing example: `0.01c per API call` (prose) | **docs** |
| [FOCUS 1.2 Pricing Unit](https://raw.githubusercontent.com/FinOps-Open-Cost-and-Usage-Spec/FOCUS_Spec/v1.2/specification/columns/pricingunit.md) | 3 | `PricingUnit`; `PricingQuantity` | `Hours`, `GB-Hours`, `1000 Requests` | **docs** |
| [FOCUS 1.2 Consumed Unit](https://raw.githubusercontent.com/FinOps-Open-Cost-and-Usage-Spec/FOCUS_Spec/v1.2/specification/columns/consumedunit.md) | 3 | `ConsumedUnit`; `ConsumedQuantity` | No literal sample; null when quantity null | **docs** |
| [Azure cost details examples](https://learn.microsoft.com/en-us/azure/cost-management-billing/automate/automation-ingest-usage-details-overview) | 3 | `UnitOfMeasure`, `Quantity` | `1 hour`, `1/day`, `1/month` | **seen** |
| [Azure MCA export schema](https://learn.microsoft.com/en-us/azure/cost-management-billing/dataset-schema/cost-usage-details-mca) | 3 | `unitOfMeasure`, `quantity` | `hour` (prose; no literal value in this schema) | **docs** |
| [Azure Retail Prices API](https://learn.microsoft.com/en-us/rest/api/cost-management/retail-prices/azure-retail-prices) | 3 | `unitOfMeasure`, `currencyCode` | `1 Hour`, `USD` | **seen** |
| [GCP standard BigQuery export](https://docs.cloud.google.com/billing/docs/how-to/export-data-bigquery-tables/standard-usage) | 3 | `usage.unit`, `usage.amount`, `usage.pricing_unit`, `usage.amount_in_pricing_units`, `price.unit` | `byte-seconds` (prose); `Bytes` (example for `price.pricing_unit_quantity`) | **docs** |
| [GCP pricing export](https://docs.cloud.google.com/billing/docs/how-to/export-data-bigquery-tables/pricing-data) | 3 | `pricing_unit`, `pricing_unit_description`, `sku_granular_usage_units` | `GiBy.mo`, `gibibyte month`, `tokens` | **docs** |
| [GCP Catalog API](https://docs.cloud.google.com/billing/v1/how-tos/catalog-api) | 3, 4 | `usageUnit`, `usageUnitDescription`, `baseUnit`, `baseUnitDescription`; conversion factor | `GiBy`, `Gibibyte`, `By`; also `byte` | **docs** |
| [OpenCost allocation JSON](https://opencost.io/assets/files/allocation-example-output-b16841b3ac91c47a920ce5fc51c69c96.json) | 2 | `cpuCoreHours`, `ramByteHours`, `gpuHours`, `networkTransferBytes`, `minutes` | `75.55915`, `40855853856.91022`, `0` | **seen** |
| [Kubecost Allocation API](https://www.ibm.com/docs/en/kubecost/self-hosted/2.x?topic=apis-allocation-api) | 2 | `cpuCoreHours`, `ramByteHours`, `pvByteHours`, `minutes` | `0.013333`, `88080384.000000`, `16.000000` | **seen** |
| [Snowflake daily metering](https://docs.snowflake.com/en/sql-reference/account-usage/metering_daily_history) | 2 | `CREDITS_USED`, `CREDITS_USED_COMPUTE`, `CREDITS_USED_CLOUD_SERVICES`, `CREDITS_ADJUSTMENT_CLOUD_SERVICES`, `CREDITS_BILLED` | `0`, `-9` (adjustment example); no unit column | **docs** |
| [Snowflake warehouse metering](https://docs.snowflake.com/en/sql-reference/account-usage/warehouse_metering_history) | 2 | `CREDITS_USED`, `CREDITS_ATTRIBUTED_COMPUTE_QUERIES` | No literal rows; idle time excluded from attributed queries | **docs** |
| [Snowflake organization currency usage](https://docs.snowflake.com/en/sql-reference/organization-usage/usage_in_currency_daily) | 2, 3, 4 | `USAGE`, `RATING_TYPE`, `CURRENCY` | `compute`, `data_transfer`, `storage` (rating codes); `USAGE` is credits for `compute`, terabytes for the other two | **docs** |

## Unit columns

AWS `pricing/unit`/`pricing_unit` is the actual billing unit; `product/pricingUnit` is separate (smallest service billing unit, and may even embed price in prose). Azure `UnitOfMeasure`/`unitOfMeasure` is case-variable; older APIs call it `Unit`. FOCUS `PricingUnit` is mandatory, `ConsumedUnit` conditional; both must be null when their associated quantity is null. GCP `usage.unit` and `usage.pricing_unit` coexist and may differ; `pricing_unit_description` explicitly provides a human-readable counterpart. Snowflake `RATING_TYPE` is not literally a unit but determines the unit of `USAGE`; `CURRENCY` is the separate currency field.

## False positives

- AWS `pricing/term` = `Reserved`/`On-Demand` and `pricing/OfferingClass` = `Standard`/`Convertible` are not units; `lineItem/UsageType` = `S3PrefixRequests` is a usage code, not an interchangeable unit. AWS SMS `product/destinationCountryISOCode` includes `GB`, `FR`, `ID` (not measurements); `product/instanceType` includes `t2.small` and `m4.large`. `lineItem/NormalizationFactor` is a ratio. Sources: AWS line-item/pricing/product dictionary above.
- GCP `location.country` can be `US`; `geo_taxonomy.regions` can be `US`. `credits.type` can include `DISCOUNT`; `currency` is monetary denomination, not the usage unit. These are distinct from usage units; sources above.
- OpenCost/Kubecost `cpuEfficiency`, `ramEfficiency`, `totalEfficiency` are ratios (sample `0.02086`, `0.93334`, `0.07855`), not percentages encoded with `%`; `gpuCount` is a count, not a unit column. Do not classify generic `cost` as a usage unit.
- Azure `UnitPrice`/`unitPrice` is a numeric price, not a unit. Snowflake `SERVICE_TYPE` is a service code; `WAREHOUSE_METERING` is not a unit.

## Temperatures

No temperature fields, unit spellings or temperature-difference fields found in these billing formats. Cloud “compute” and “storage” are not physical temperatures.

## Surprises

- In this slice, separate columns are frequent in provider billing; units embedded in values are rarer and occur in AWS product metadata/description, not ordinary usage amounts. Kubernetes names and Snowflake credit fields instead encode the unit in the field name.
- FOCUS’s [Unit Format](https://raw.githubusercontent.com/FinOps-Open-Cost-and-Usage-Spec/FOCUS_Spec/v1.2/specification/attributes/unit_format.md) recommends `GB`, `Seconds`, `GB-Hours`, `GB/Hour`, `1000 Tokens`, `Units/3 Months`; `GBs` is invalid and `gigabyte-seconds` is explicitly noncompliant. It permits provider-specific count nouns.
- GCP catalog `GiBy` versus `By` and `usage.unit` versus `usage.pricing_unit` require conversion, not merely sharing an axis. Azure explicitly warns invoice/price-sheet unit scale may differ from daily cost details: `1/day` versus `1/month`.
- No blanket frequency estimate across real billing rows: samples are official but mostly not full exports.
