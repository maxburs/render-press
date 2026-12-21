//! Draws a timeline plan: each lane's rows of spans as bars colored by
//! state, with the lane's name on its first row.

use super::TimelinePlan;
use crate::draw::Style;
use crate::draw::bars::{self, Bar, Bars, Group};
use crate::draw::theme;
use crate::kit::scene::Scene;
use crate::plan::{End, Meaning};

pub(crate) fn draw(plan: &TimelinePlan, warnings: &[String], style: &Style) -> Scene {
    let meaning = |key: Option<usize>| key.map_or(Meaning::Palette(0), |k| plan.keys[k].meaning);
    let spans = || plan.lanes.iter().flat_map(|l| &l.rows).flatten();
    let states = theme::states(style.theme, spans().map(|span| meaning(span.key)));
    let mut groups = Vec::new();
    let mut bars = Vec::new();
    let mut row = 0;
    for lane in &plan.lanes {
        groups.push(Group {
            label: lane.name.clone(),
            rows: lane.rows.len(),
        });
        for spans in &lane.rows {
            bars.extend(spans.iter().map(|span| Bar {
                row,
                start: span.start,
                end: span.end,
                color: states.color(meaning(span.key)),
                label: span.key.map(|k| plan.keys[k].value.as_str()),
                open: span.open,
            }));
            row += 1;
        }
    }
    // Downtime is often a sliver between long states: draw it last, so the
    // pixel it shares with its neighbors is red.
    let bad = states.color(Meaning::Bad);
    bars.sort_by_key(|bar| bar.color == bad);

    let mut legend: Vec<(String, _)> = plan
        .keys
        .iter()
        .filter(|k| k.meaning != Meaning::Other)
        .map(|k| (k.value.clone(), states.color(k.meaning)))
        .collect();
    let others = plan
        .keys
        .iter()
        .filter(|k| k.meaning == Meaning::Other)
        .count();
    if others > 0 {
        let color = states.color(Meaning::Other);
        legend.push((format!("{others} others"), color));
    }
    let axis = plan.options.x_title(|| match &plan.end {
        End::Column { column } => format!("{} → {column}", plan.start),
        End::Duration { column } => format!("{} + {column}", plan.start),
        End::Changes => plan.start.clone(),
    });
    if !plan.options.legend() {
        legend.clear();
    }
    bars::draw(
        &Bars {
            groups,
            bars,
            domain: (plan.domain[0], plan.domain[1]),
            format: &plan.format,
            zone: plan.zone.as_ref(),
            title: plan.options.title(),
            axis_title: axis,
            legend_title: plan.color.as_deref(),
            legend,
            separate: !matches!(plan.end, End::Changes),
            shades: Vec::new(),
            warnings,
        },
        style,
    )
}
