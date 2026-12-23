# Glossary

Words that have caused a mix-up, with the one meaning each should have in
`--help`, errors, docs and names in code. Everyday uses, such as "a kind of
chart", are fine. RFCs and research that are finished keep their wording.

Add a word only once it has confused someone or been used for two things, and
keep the list to about ten.

| Word | Meaning |
|---|---|
| **Bar** | Shows a value by its length, in a bar or column chart. A stretch of time in a timeline or flame chart is a **span**. |
| **Series** | Rows with the same combination of values in the `--by` columns, [as in Kusto](https://learn.microsoft.com/en-us/kusto/query/render-operator). In a timeline, `--by` makes lanes instead. A wide table's value columns are **measures**. |
| **Kind** | How bars or areas are stacked, as in the planned `--kind`. What a column holds, such as numbers or text, is its **type**. |
| **Pick** | Choose which columns a chart uses. Working out a column's type is **detecting** it. Avoid "infer", which could mean either. |
