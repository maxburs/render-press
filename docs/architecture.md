# Architecture

How a table becomes a chart. Boxes are code in `render`, slanted boxes are
data passed between them, and rounded boxes are outside its process. The
overview in [src/lib.rs](../src/lib.rs) says more about each module.

Update the diagram in the change that adds, removes or moves a box or an
arrow, so the change's diff shows the architecture before and after.

```mermaid
flowchart TD
    module(["Nushell module"])
    bash(["bash"])
    input["input, kit::table<br/>CSV, JSON, JSON Lines,<br/>or the module's typed JSON"]
    planning["charts, plan<br/>detect types, pick columns"]
    plan[/"plan<br/>no pixels or colors"/]
    drawing["charts, draw, kit::svg<br/>draw the plan on<br/>plotters' SVG backend"]
    svg[/"SVG"/]
    resvg["kit::svg<br/>resvg draws the SVG"]
    png[/"PNG"/]
    terminal["kit::terminal<br/>shows the PNG as a<br/>kitty graphics image"]
    out(["a file or stdout"])

    module -- "render linechart --plan" --> input
    module <-- "as JSON to the module,<br/>back with render draw" --> plan
    bash -- "render linechart" --> input
    input --> planning --> plan
    plan --> drawing --> svg --> resvg --> png
    terminal -. "size and colors" .-> drawing
    png -- inline --> terminal
    svg --> out
    png --> out
```

- **From bash,** `render linechart` (or `timeline` or `flamechart`) reads a
  table, plans the chart and draws it, inline or to a file with `--out`.
- **From Nushell,** the module's `render linechart` passes the table, with its
  column types, to `render linechart --plan`, and returns a record holding
  the plan. Showing the chart sends the plan back to `render draw`. So do
  `to png` and `to svg`, which return what it writes to stdout, for `save`.
  With `--out`, the module runs `render linechart --out` instead, as bash
  would. The module is embedded in `render`, and `render init nu` prints it.
- **Inline,** the chart is drawn to fit the terminal, in its colors unless
  `--theme` is given.
