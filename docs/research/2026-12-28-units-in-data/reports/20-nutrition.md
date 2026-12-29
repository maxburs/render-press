# Food and nutrition: where units live

## Sources

`seen` = fetched actual data/sample; `docs` = official documentation or published schema/example; `unverified` = secondary-source claim. Values below are quoted verbatim.

| Dataset/API/format | Evidence | Where | Exact names | Sample values |
|---|---|---|---|---|
| [USDA FoodData Central: nutrient.csv](https://fdc.nal.usda.gov/fdc-datasets/FoodData_Central_Supporting_Data_csv_2022-10-28.zip) | **seen** | 3, 4 | `unit_name` (join via `id`/`nutrient_id`) | `"G"`, `"KCAL"`, `"kJ"`, `"UG"`, `"IU"`, `"PH"`, `"SP_GR"` |
| [USDA Foundation: food_nutrient.csv](https://fdc.nal.usda.gov/fdc-datasets/FoodData_Central_foundation_food_csv_2026-10-29.zip) | **seen** | 4 | `nutrient_id`, `amount`; no unit field | `1051` / `56.3`; `1002` / `1.28` |
| [USDA Foundation: food_portion.csv + measure_unit.csv](https://fdc.nal.usda.gov/fdc-datasets/FoodData_Central_foundation_food_csv_2026-10-29.zip) | **seen** | 3, 4 | `measure_unit_id`, lookup `name`, `gram_weight` | `1001` → `"tablespoon"`; `1000` → `"cup"`; `"bar"`, `"bird"`, `"biscuit"` |
| [USDA field descriptions](https://fdc.nal.usda.gov/docs/Download_Field_Descriptions_Oct2020.pdf) | **docs** | 3, 4 | Branded `serving_size_unit`, survey input `unit`; nutrient unit per 100g | `gram or ml` (documentation) |
| [Open Food Facts: current CSV export](https://static.openfoodfacts.org/data/en.openfoodfacts.org.products.csv.gz) | **seen** | 1, 2, 4 | `quantity`, `serving_size`, `serving_quantity`; no `_unit` columns in actual header | `"350 g"`, `"1 g"`, `"1.61 ONZ (45 g)"`; `1.0` |
| [Open Food Facts: CSV field dictionary](https://static.openfoodfacts.org/data/data-fields.txt) | **docs** | 2, 4 | `energy-kj_100g`, `energy-kcal_100g`, `proteins_100g`, `alcohol_100g`, `ph_100g` | `2524`, `617`, `8` from CSV; dictionary says alcohol is `% vol`, pH no unit |
| [Open Food Facts: product API](https://world.openfoodfacts.org/api/v2/product/3017620422003.json?fields=product_name,nutriments) | **seen** | 2, 3 | `energy-kcal_unit`, `energy-kj_unit`, `fat_unit`, `proteins_unit`, `nova-group_unit`, `sodium_modifier` | `"kcal"`, `"kJ"`, `"g"`, `""` (nova), `"~"` (sodium modifier) |
| [UK CoFID 2021 workbook](https://www.gov.uk/government/publications/composition-of-foods-integrated-dataset-cofid) | **seen** | 2, 4 | `Water (g)`, `Energy (kcal) (kcal)`, `Energy (kJ) (kJ)`, `Sodium (mg)`, `Selenium (µg)` | `76.7`, `151`, `625`, `240`, `N` (no reliable data), `Tr` (trace) |
| [UK CoFID guide](https://assets.publishing.service.gov.uk/media/60538e66d3bf7f03249bac58/McCance_and_Widdowsons_Composition_of_Foods_integrated_dataset_2021.pdf) | **docs** | 2, 4 | Header rows 1–3; `FA`/`Food` in fatty-acid sheets | `g/100g food`, `g/100g fatty acid methyl esters`; alcoholic beverages per 100ml |
| [Canadian Nutrient File 2015: NUTRIENT NAME.csv and NUTRIENT AMOUNT.csv](https://www.canada.ca/en/health-canada/services/food-nutrition/healthy-eating/nutrient-data/canadian-nutrient-file-2015-download-files.html) | **seen** | 3, 4 | `NutrientUnit`, `NutrientID`, `NutrientSymbol`; `NutrientValue` | `g`, `kCal`, `mg`, `kJ`, `µg`, `IU`, `NE`; amounts `9.54`, `15.7`; per 100g edible portion |
| [Canadian Nutrient File: MEASURE NAME.csv](https://www.canada.ca/en/health-canada/services/food-nutrition/healthy-eating/nutrient-data/canadian-nutrient-file-2015-download-files.html) | **seen** | 1, 4 | `MeasureDescription`, `MeasureDescriptionF`, `MeasureID` | `1 fish (500 g)`, `1 bar (75 ml)`, `1 beet (5 cm dia)` |
| [Food.com: RAW_recipes.csv 100-line extract](https://berd-platform.de/records/dmajj-zp851) | **seen** | 1, 4, 5 | `nutrition`, `minutes`, `steps` | `[51.5, 0.0, 13.0, 0.0, 2.0, 0.0, 4.0]`; `55`; `preheat oven to 425 degrees f`, `350^f` |
| [Food.com: data dictionary](https://practicaldsc.org/wn25/final-project/datasets/recipes-and-ratings/) | **docs** | 4 | `nutrition`: calories (#), total fat/sugar/sodium/protein/saturated fat/carbohydrates (PDV) | `PDV` = “percentage of daily value” |
| [RecipeNLG data card](https://huggingface.co/datasets/mbien/recipe_nlg) | **docs** | 1, 5 | `ingredients`, `directions`; `ner` strips quantities | `1 c. firmly packed brown sugar`, `1/2 tsp. vanilla`, `2 Tbsp. butter or margarine`; `medium heat`, `5 minutes` |
| [Recipe1M+ nutritional subset](https://github.com/torralba-lab/im2recipe-Pytorch#recipes-with-nutritional-info) | **docs** | 2, 3, 4 | `unit[].text`, `quantity[].text`, `nutr_values_per100g`, `nutr_per_ingredient`, `weight_per_ingr` | `"ounce"`, `"cup"`; `"8"`, `"1/4"`; per100g `energy: 81.12946131894766` |

## Unit columns and false positives

- USDA `unit_name` is a lookup, not beside `amount`. Values include uppercase `G`, `MG`, `KCAL`, `UG`, lowercase `kJ`, plus `IU`, `MCG_RE`, `MG_ATE`, `UMOL_TE`, `MG_GAE`, `PH`, `SP_GR`. Lookup `name` holds `cup`, `tablespoon`, but also `bar`, `bird`, `biscuit`.
- Canada’s CSV spells it `NutrientUnit`; its [official schema](https://www.canada.ca/en/health-canada/services/food-nutrition/healthy-eating/nutrient-data/canadian-nutrient-file-compilation-canadian-food-composition-data-database-structure.html) says `Unit` (and `NutrientNameID`, versus actual `NutrientID`). `NutrientSymbol` is **not** a unit: `K`, `NA`, `FE`, `CA` stand for potassium, sodium, iron, calcium.
- OFF `_unit` keys exist in the API, not CSV. API `nova-group_unit` is blank; `sodium_modifier` = `~` is an approximation marker. CSV `nutriscore_grade` includes `e` and `unknown`; `nova_group` includes `3`/`1` (classifications).
- CoFID `Group` has `H` and `DG`; `N` means missing/unreliable and `Tr` means trace, not units. CoFID nutrient acronyms `K`, `P`, `I`, `NA`, `FE` are nutrient identifiers, not unit columns.
- Recipe1M `unit` is genuine but nested, parallel to `quantity`. Food.com `calorie_level` (`0`, `1` in PP CSV) is ordinal; `minutes` is duration. `nutrition` is a positional encoded list.

## Temperatures

Food.com raw `steps`: `preheat oven to 425 degrees f`, `preheat oven to 350^f`, `bake at 350 degrees` (no scale). Its [public recipe page](https://www.food.com/recipe/1-brownies-in-the-world-best-ever-333281) writes `350°F` and `medium-low heat`. CoFID/USDA/Canada/OFF nutrient data showed no temperatures. RecipeNLG’s example gives `medium heat`. No temperature differences (`Δ°F`, `°C rise`) were seen.

## Surprises and prevalence

- Across seven families (USDA, OFF, CoFID, Canada, Food.com, RecipeNLG, Recipe1M), three expose explicit separate unit fields (USDA, Canada, Recipe1M); OFF adds a fourth if APIs count, but its CSV does not. No population prevalence is inferable.
- Nutrient units depend on nutrient identity: grams/mg/µg; vitamin A/D and niacin have specialized activity units. OFF’s `100g` suffix means 100g **or 100ml**; `alcohol_100g` is percent volume, not grams.
- OFF’s live CSV has no `_serving` columns, although its dictionary describes them; it has `serving_size`/`serving_quantity`.
- CoFID’s `Energy (kcal) (kcal)` is duplicated; units and acronyms occupy separate spreadsheet rows. Canada’s schema/CSV mismatch matters for header recognition.
