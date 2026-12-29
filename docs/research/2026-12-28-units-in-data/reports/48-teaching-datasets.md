# Teaching and ML datasets: where units live

Scope: 19 sources/formats; all had raw data fetched, plus documentation. Numbers 1–5 are the brief’s locations. No sampling-based frequency claim; the patterns below describe this slice.

## Sources

| Dataset/API/format | Where | Exact names and sample values | Status |
|---|---|---|---|
| [UCI Iris](https://archive.ics.uci.edu/dataset/53/iris) / [raw](https://archive.ics.uci.edu/ml/machine-learning-databases/iris/iris.data) | 4; 5 in raw | `sepal length`, `sepal width`, `petal length`, `petal width`: `5.1`, `3.5`, `1.4`, `0.2`; raw headerless | seen |
| [UCI Air Quality](https://archive.ics.uci.edu/dataset/360/air+quality) / [archive](https://archive.ics.uci.edu/static/public/360/air+quality.zip) | 4; 5 in raw for T/RH | `T`: `13,6`, `13,3`; `RH`: `48,9`, `47,7`; `CO(GT)`: `2,6`, `2` | seen |
| [Vega Seattle weather](https://vega.github.io/vega-datasets/datasets/seattle_weather/) / [raw](https://raw.githubusercontent.com/vega/vega-datasets/main/data/seattle-weather.csv) | 4; 5 in raw | `temp_max`: `12.8`, `10.6`; `temp_min`: `5.0`, `2.8`; `precipitation`: `0.0`, `10.9`; `wind`: `4.7`, `4.5` | seen |
| [Seaborn penguins](https://raw.githubusercontent.com/mwaskom/seaborn-data/master/penguins.csv) | 2 | `bill_length_mm`: `39.1`, `39.5`; `flipper_length_mm`: `181`, `186`; `body_mass_g`: `3750`, `3800` | seen |
| [Seaborn iris](https://raw.githubusercontent.com/mwaskom/seaborn-data/master/iris.csv) | 5; 4 via [source](https://archive.ics.uci.edu/dataset/53/iris) | `sepal_length`: `5.1`, `4.9`; `petal_width`: `0.2`, `0.2`; `species`: `setosa` | seen |
| [Seaborn diamonds](https://raw.githubusercontent.com/mwaskom/seaborn-data/master/diamonds.csv) / [dictionary](https://ggplot2.tidyverse.org/reference/diamonds.html) | 4; 5 in raw for x/y/z, price | `color`: `E`, `I`; `clarity`: `SI2`, `VS1`; `x`: `3.95`, `3.89`; `price`: `326`, `327` | seen |
| [R airquality](https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/airquality.html) / [CSV](https://raw.githubusercontent.com/vincentarelbundock/Rdatasets/master/csv/datasets/airquality.csv) | 4; 5 in raw | `Temp`: `67`, `72`; `Wind`: `7.4`, `8`; `Ozone`: `41`, `36` | seen |
| [R mtcars](https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/mtcars.html) / [CSV](https://raw.githubusercontent.com/vincentarelbundock/Rdatasets/master/csv/datasets/mtcars.csv) | 2/4; 5 for some | `mpg`: `21`, `22.8`; `wt`: `2.62`, `2.32`; `qsec`: `16.46`, `18.61` | seen |
| [R pressure](https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/pressure.html) / [CSV](https://raw.githubusercontent.com/vincentarelbundock/Rdatasets/master/csv/datasets/pressure.csv) | 4; 5 in raw | `temperature`: `0`, `20`; `pressure`: `2e-4`, `0.0012` | seen |
| [TidyTuesday Palmer penguins raw](https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2020/2020-07-28/penguins_raw.csv) / [dictionary](https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2020/2020-07-28/readme.md) | 2 | `Culmen Length (mm)`: `39.1`, `39.5`; `Body Mass (g)`: `3750`, `3800`; `Delta 15 N (o/oo)`: `8.94956`, `8.36821` | seen |
| [TidyTuesday weather](https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2022/2022-12-20/weather_forecasts.csv) / [dictionary](https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2022/2022-12-20/readme.md) | 2/4/5 | `forecast_hours_before`: `48`, `12`; `observed_temp`: `70`, `42`; `forecast_temp`: `70`, `39`; `observed_precip`: `0`, `0.09` (inches) | seen |
| [TidyTuesday FeederWatch](https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2023/2023-01-10/PFW_2021_public.csv) / [dictionary](https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2023/2023-01-10/readme.md) | 2/4/5 | `effort_hrs_atleast`: `1.001`, `8.001`; `snow_dep_atleast`: `5`, `0`; [site data](https://raw.githubusercontent.com/rfordatascience/tidytuesday/main/data/2023/2023-01-10/PFW_count_site_data_public_2021.csv) `count_area_size_sq_m_atleast`: `1.01`, `375.01` | seen |
| [Kaggle Iris](https://www.kaggle.com/api/v1/datasets/download/uciml/iris/Iris.csv) | 2 | `SepalLengthCm`: `5.1`, `4.9`; `PetalWidthCm`: `0.2`, `0.2`; `Species`: `Iris-setosa` | seen |
| [Kaggle Learn Iowa](https://www.kaggle.com/api/v1/datasets/download/dansbecker/home-data-for-ml-course/train.csv) / [course](https://raw.githubusercontent.com/Kaggle/learntools/master/notebooks/machine_learning/raw/ex3.ipynb) / [Ames dictionary](https://jse.amstat.org/v19n3/decock/DataDocumentation.txt) | 2/4 | `LotArea`: `8450`, `9600`; `1stFlrSF`: `856`, `1262`; `2ndFlrSF`: `854`, `0`; `SalePrice`: `208500`, `181500` | seen |
| [Kaggle Learn Melbourne](https://www.kaggle.com/api/v1/datasets/view/dansbecker/melbourne-housing-snapshot) / [course](https://raw.githubusercontent.com/Kaggle/learntools/master/notebooks/machine_learning/raw/tut2.ipynb) / [file](https://www.kaggle.com/api/v1/datasets/download/dansbecker/melbourne-housing-snapshot/melb_data.csv) | 4/5 | `Price`: `1480000.0`, `1035000.0`; `Distance`: `2.5`, `2.5`; `Landsize`: `202.0`, `156.0` | seen |
| [scikit-learn Iris](https://scikit-learn.org/stable/datasets/toy_dataset.html) / [loader](https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/sklearn/datasets/_base.py) / [raw](https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/sklearn/datasets/data/iris.csv) | 2/4; 5 in raw | `sepal length (cm)`, `petal width (cm)` (loader); raw: `5.1`, `0.2` | seen |
| [scikit-learn diabetes](https://scikit-learn.org/stable/datasets/toy_dataset.html) / [original](https://www4.stat.ncsu.edu/~boos/var.select/diabetes.tab.txt) | 4/5 | `age`: age in years; `sex`: `2`, `1`; `bmi`: `32.1`, `21.6`; `bp`: `101`, `87`; `s1`–`s6` | seen |
| [scikit-learn Linnerud](https://scikit-learn.org/stable/datasets/toy_dataset.html) / [exercise](https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/sklearn/datasets/data/linnerud_exercise.csv) / [physiology](https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/sklearn/datasets/data/linnerud_physiological.csv) | 5 | `Chins`: `5`, `2`; `Situps`: `162`, `110`; `Weight`: `191`, `189`; `Pulse`: `50`, `52` | seen |
| [UCI/scikit Wine](https://archive.ics.uci.edu/dataset/109/wine) / [docs](https://scikit-learn.org/stable/datasets/toy_dataset.html) / [raw](https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/sklearn/datasets/data/wine_data.csv) | 4/5 | `Alcohol`: `11.0`, `14.8` (documented range); `Magnesium`: `70.0`, `162.0`; `OD280/OD315 of diluted wines` | seen |

## Unit columns

None in the observation tables inspected. UCI’s website does have a metadata column literally `Units`: `cm` for Iris; `mg/m^3`, `microg/m^3`, `ppb` and blanks for Air Quality; blanks for Wine’s displayed variables. The Python API exposes it as `units`, separate metadata, not a row-aligned observation column. TidyTuesday dictionary fields `variable`, `class`, `description` are metadata, not a unit column. No standalone `unit`, `units`, `unit_of_measurement`, `uom`, codes, words or blank-as-unit-column evidence in these tables.

## False positives

- Seaborn diamonds `color`: `F`, `E`, `I`, `J` (F is a color grade, not Fahrenheit). `clarity`: `SI2`, `SI1`, `VS1` are not units.
- UCI Air Quality `CO(GT)`, `NOx(GT)`: `GT` is ground truth, not a unit; `PT08.S1(CO)` is a sensor, not a unit column. `TidyTuesday weather` `possible_error`: `none` is an error flag, not a unit.
- Kaggle Iowa `MSZoning`: `RL`; `HeatingQC`: `Ex`, `TA`; `BldgType`: `1Fam`; these are categorical, not measurement units. `Unit` in a housing description means a dwelling, not a field name.

## Temperatures

R `Temp`: Fahrenheit (maximum daily); UCI `T`: °C (metadata); Vega `temp_max`/`temp_min`: °C (metadata); R `temperature`: degrees C (metadata). TidyTuesday `observed_temp`/`forecast_temp`: dictionary does not state a unit; values are bare integers. No explicit temperature-difference field or Δ°C/Δ°F marking seen: TidyTuesday’s forecast and observation are separate; `possible_error` is not that difference. Palmer `Delta 15 N`/`Delta 13 C` are isotope deltas, not temperature.

## Surprises

- The same Iris data is headerless at UCI, bare-named at Seaborn, `Cm`-suffixed at Kaggle, and parenthesized `(cm)` in scikit’s loader. File-only consumers need name patterns or a schema.
- Kaggle Iowa’s `SF` is square feet per Ames dictionary; `LotArea` lacks a suffix. Melbourne’s `Landsize`/`Distance` have no explicit unit in Kaggle’s description; `Price` is “dollars,” without a currency code there.
- R `mtcars`: `wt` is 1000 lbs; `qsec` is 1/4-mile time (unit not explicitly stated in that dictionary); `mpg` is US gallons. Scikit diabetes standardizes features by default; raw-source units must not be inferred for those transformed values. Linnerud’s `Weight`, `Waist` and `Pulse` lack explicit units in its official documentation.
