# ERP, inventory and commerce: unit placement

## Sources

**seen** = fetched; **docs** = documentation/secondary reference, not a live API call. “1–5” are the brief’s locations. No frequency estimate is justified.

| Dataset/API/format and URL | Where | Exact column/field and quoted sample values | Evidence |
|---|---|---|---|
| [SAP material master MARA-MEINS](https://www.sapdatasheet.org/abap/tabl/mara-meins.html); [MEINS data element](https://www.sapdatasheet.org/abap/dtel/meins.html) | 3, 4 | `MARA-MEINS`, `BASE_UOM`; field is 3 characters; examples not supplied | docs; SAP dictionary mirror |
| [SAP T006 units](https://www.sapdatasheet.org/abap/tabl/t006.html); [MSEHI](https://www.sapdatasheet.org/abap/tabl/t006-msehi.html); [MEINS_ISO](https://www.sapdatasheet.org/abap/dtel/meins_iso.html) | 4 | `MSEHI`, `ISOCODE`, `BASE_UOM_ISO`; no examples | docs; dictionary mirror |
| [SAP Product API: alternative units](https://help.sap.com/docs/SAP_S4HANA_ON-PREMISE/a6b654920ec14f41ba51531ec3eb88b9/93695a80beb84077af159271ff1ae3f3.html) | 3, 4 | `Product`, `AlternativeUnit`, `QuantityNumerator`, `QuantityDenominator`; no examples | docs; search-index text; Help is JS-only |
| [Odoo 19 product template source](https://raw.githubusercontent.com/odoo/odoo/19.0/addons/product/models/product_template.py); [UoM records](https://raw.githubusercontent.com/odoo/odoo/19.0/addons/uom/data/uom_data.xml) | 3, 4 | `uom_id` references `uom.uom`; `uom_name` is related `uom_id.name`: `Units`, `kg`, `Pack of 6` | seen; code/data |
| [Odoo 17 purchase UoM](https://raw.githubusercontent.com/odoo/odoo/17.0/addons/product/models/product_template.py); [19 supplier unit](https://raw.githubusercontent.com/odoo/odoo/19.0/addons/product/models/product_supplierinfo.py) | 3, 4 | v17 `uom_po_id` (“Purchase UoM”); v19 `product_uom_id` (“Unit”); no rows | seen; code |
| [Odoo sales/warehouse UoM guide](https://www.odoo.com/documentation/master/applications/inventory_and_mrp/inventory/product_management/configure/uom.html); [purchase order CSV](https://www.odoo.com/documentation/19.0/_downloads/7817419a03a0b986e8763e7876ef2e71/o2m-purchase-order-lines.csv) | 3, 4, 5 | UI `Unit`; CSV `Order Lines / Quantity` = `20`, `30`; no unit column in that CSV | seen; guide and actual sample |
| [Business Central item API](https://learn.microsoft.com/en-us/dynamics365/business-central/dev-itpro/api-reference/v2.0/api/dynamics_item_get); [unit API](https://learn.microsoft.com/en-us/dynamics365/business-central/dev-itpro/api-reference/v2.0/api/dynamics_unitofmeasure_get) | 3, 4 | `baseUnitOfMeasureCode` = `PCS`; `code` = `BOX`, `displayName` = `Box`, `internationalStandardCode` = `BX`, `symbol` = `""` | docs; official example JSON |
| [Dynamics 365 Supply Chain unit setup](https://learn.microsoft.com/en-us/dynamics365/supply-chain/pim/tasks/manage-unit-measure); [warehouse sequence](https://learn.microsoft.com/en-us/dynamics365/supply-chain/warehousing/unit-measure-stocking-policies) | 3, 4 | `Unit` = `ea`, `cm`, `Pcs`, `Box`, `PL`; `Description` = `Each`, `Centimeter` | docs; official UI and examples |
| [NetSuite Units Type CSV](https://docs.oracle.com/en/cloud/saas/netsuite/ns-online-help/article_0622010835.html); [item assignment](https://docs.oracle.com/en/cloud/saas/netsuite/ns-online-help/section_N2212390.html) | 2, 3, 4 | `Name` = `Inch`, `Foot`; `Abbreviation` = `in`, `ft`; `Base Unit` = `Yes`, `No`; item fields `Stock Units`, `Purchase Units`, `Sale Units` | seen; official CSV example |
| [Shopify product CSV](https://help.shopify.com/cdn/shopifycloud/product-knowledge/production/csv/product_template.csv); [column guide](https://help.shopify.com/en/manual/products/import-export/using-csv) | 2, 3 | `Weight value (grams)` = `150`, `500`; `Weight unit for display` = `g`; `Packed product dimension unit` = `cm`; `Unit price total measure unit` = `ml`; `Unit price base measure unit` = `ml` | seen; official CSV and guide |
| [Shopify legacy REST variant](https://shopify.dev/docs/api/admin-rest/latest/resources/product-variant) | 3 | `weight` = `100`, `weight_unit` = `oz`; another example `weight_unit` = `lb` | docs; official example JSON |
| [Amazon Seller Central flat-file headers](https://sellercentral-europe.amazon.com/seller-forums/discussions/t/85dcea477ef49a6ef386d5d0691eceec) | 2, 3 | `item_weight_unit_of_measure`, `item_volume_unit_of_measure`, `package_weight_unit_of_measure`, `unit_count_type`; headers shown, data omitted | seen; user-posted 2018 template |
| [Amazon India flat-file guide](https://exceldatapro.com/amazon-product-flat-file/) | 2, 3 | “Item weight unit of measure” = `GR`, `KG`, `OZ`, `MG`, `LB`; “Package length unit of measure” = `CM`, `FT`, `IN`, `M`, `MM`; “Shelf Life (in days)” | seen; third-party guide to Amazon template |
| [WooCommerce official sample CSV](https://raw.githubusercontent.com/woocommerce/woocommerce/trunk/plugins/woocommerce/sample-data/sample_products.csv); [schema](https://github.com/woocommerce/woocommerce/wiki/Product-CSV-Import-Schema) | 2, 5 | `Weight (lbs)` = `.5`, `1.5`; `Length (in)` = `24`, `10`; `Width (in)`, `Height (in)`; no separate UoM column | seen; official CSV and schema |
| [GS1 GDSN T3780 units](https://gs1.se/services/codelist/3.1/T3780.xml); [T3781 temperature](https://gs1.se/services/codelist/3.1/T3781.xml) | 4 | XML `value`: `EA` (Each), `H87` (Piece), `DZN` (Dozen), `KGM` (Kilogram); temperature `CEL`, `FAH`, `KEL` | seen; GS1 Sweden official XML |
| [GS1 ESAP T0055 units](https://gs1.se/en/guides/documentation/code-lists/t0055-unit-of-measure/); [T0137 packaging types](https://gs1.se/services/codelist/3.1/T0137.xml) | 4 | `Code value`: `GRM`, `KGM`, `LTR`; packaging `BX` = Box, `CT` = Carton | seen; GS1 Sweden official |

## Unit columns and false positives

- Generic `unit`/`uom`: Odoo uses `Unit` in UI and `uom_id` in ORM; ERP UoMs include count/packaging names. SAP `MEINS` is not generic `unit`; `MSEHI` is an internal key, `ISOCODE` an ISO code. Exact Amazon `unit_of_measure` was not observed in the 2018 template; it had qualified headers like `item_weight_unit_of_measure`. Don’t assume it is universal.
- `Base Unit` in NetSuite is Boolean `Yes`/`No`, not a measure; `Type Name` = `Length` is a unit class, not a unit. `Unit Price` (Odoo), `Unit price total measure` and `Unit price base measure` (Shopify) are numeric amounts, not UoMs. Shopify `SKU` is an identifier, not a unit; `Option1 value` contains `Small`, `Medium`, `Large`, `XL`. WooCommerce `Attribute 2 value(s)` contains `Large, Medium, Small`. Amazon `unit_count` is numeric; `unit_count_type` is the qualifier. GS1 `BX` means Box as a **packaging type**; it is not a unit in T3780, though Business Central separately demonstrates `BOX` mapped to `BX`.
- Shopify’s `Weight unit for display` is explicitly display-only: `500` in `Weight value (grams)` is grams regardless of display. The sample contains `g`; docs say `kg` is default and allow `lb`, `oz`.

## Temperatures

- GS1 T3781 maps `CEL` → Celsius/`°C`, `FAH` → Fahrenheit/`°F`, `KEL` → Kelvin; 1 Kelvin degree = 1 Celsius degree, but differences aren’t marked separately. Amazon labels `Flash point (°C)?`, internally `flash_point`; no `temp_c`/`tempF` or difference notation found. No temperatures in sampled commerce CSVs.

## Surprises

- Stock, purchase and sales can use different UoMs; SAP updates quantities in base units, while Odoo/NetSuite convert across documents. A row’s UoM needn’t apply to every numeric column.
- ERP quantities can have UoM in metadata (SAP), an ID (Odoo), or none in an export (WooCommerce/Odoo example). Codes can be platform-local (`PCS`, `BOX`) or standardized (`KGM`); symbols can be blank.
