# Architecture

How a table becomes a chart. Boxes are code in `render`, slanted boxes are
data passed between them, and rounded boxes are outside its process. The
overview in [src/lib.rs](../src/lib.rs) says more about each module.

Update the diagram in the change that adds, removes or moves a box or an
arrow, so the change's diff shows the architecture before and after.
GitHub wraps a box's label at 120 pixels, about 15 characters, so break
labels into short lines with `<br/>`.

```mermaid
flowchart TD
    module(["Nushell module"])
    bash(["bash"])
    input["input, kit::table<br/>CSV, JSON,<br/>JSON Lines, or<br/>the module's<br/>typed JSON"]
    types["plan::types<br/>detect each<br/>column's type"]
    planning["charts,<br/>plan::pick,<br/>plan::xy<br/>pick columns,<br/>prepare data"]
    plan[/"plan<br/>no pixels<br/>or colors"/]
    layout["charts,<br/>draw::xy,<br/>draw::bars<br/>lay out plot<br/>areas, axes and<br/>legend, shorten<br/>texts to fit"]
    painting["charts, draw,<br/>kit::scene<br/>paint the layout<br/>as shapes"]
    scene[/"scene<br/>shapes in<br/>CSS pixels"/]
    writer["kit::scene<br/>writes the<br/>scene as SVG"]
    svg[/"SVG"/]
    resvg["kit::scene<br/>resvg draws<br/>the SVG"]
    png[/"PNG"/]
    terminal["kit::terminal<br/>shows the PNG<br/>as a kitty<br/>graphics image"]
    out(["a file or stdout"])

    module -- "render linechart --plan" --> input
    module <-- "as JSON to the module,<br/>back with render draw" --> plan
    bash -- "render linechart" --> input
    input --> types --> planning --> plan
    plan --> layout --> painting --> scene --> writer --> svg --> resvg --> png
    terminal -. "size and colors" .-> layout
    png -- inline --> terminal
    svg --> out
    png --> out
```

- **From bash,** `render linechart` (or `barchart`, `columnchart`, `timeline`
  or `flamechart`) reads a
  table, plans the chart and draws it, inline or to a file with `--out`.
- **From Nushell,** the module's `render linechart` passes the table, with its
  column types, to `render linechart --plan`, and returns a record holding
  the plan. Showing the chart sends the plan back to `render draw`. So do
  `to png` and `to svg`, which return what it writes to stdout, for `save`.
  With `--out`, the module runs `render linechart --out` instead, as bash
  would. The module is embedded in `render`, and `render init nu` prints it.
- **Inline,** the chart is drawn to fit the terminal, in its colors unless
  `--theme` is given.
- **`--explain`** lays out the chart as it would for a file, then prints JSON
  made from the plan and the warnings from drawing it. With `--out`, it writes
  the file too.
- **At layout time,** a column chart can leave out categories that don't
  fit at two pixels per bar. It warns under the chart and on stderr, or in the
  JSON with `--explain`; the saved plan can still draw those categories at a
  wider size.
