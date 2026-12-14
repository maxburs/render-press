//! Draws a timeline plan: each lane's rows of spans as bars colored by
//! state, with the lane's name on its first row.

use super::Style;
use super::bars::{self, Bar, Bars, Group};
use super::theme;
use crate::plan::{End, Meaning, TimelinePlan};

pub(super) fn draw(plan: &TimelinePlan, warnings: &[String], style: &Style) -> String {
    let meaning = |key: Option<usize>| key.map_or(Meaning::Palette(0), |k| plan.keys[k].meaning);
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
                color: theme::state_color(meaning(span.key), style.theme),
                label: span.key.map(|k| plan.keys[k].value.as_str()),
                open: span.open,
            }));
            row += 1;
        }
    }
    // Downtime is often a sliver between long states: draw it last, so the
    // pixel it shares with its neighbors is red.
    let bad = theme::state_color(Meaning::Bad, style.theme);
    bars.sort_by_key(|bar| bar.color == bad);

    let mut legend: Vec<(String, _)> = plan
        .keys
        .iter()
        .filter(|k| k.meaning != Meaning::Other)
        .map(|k| (k.value.clone(), theme::state_color(k.meaning, style.theme)))
        .collect();
    let others = plan
        .keys
        .iter()
        .filter(|k| k.meaning == Meaning::Other)
        .count();
    if others > 0 {
        let color = theme::state_color(Meaning::Other, style.theme);
        legend.push((format!("{others} others"), color));
    }
    let axis = match &plan.end {
        End::Column { column } => format!("{} → {column}", plan.start),
        End::Duration { column } => format!("{} + {column}", plan.start),
        End::Changes => plan.start.clone(),
    };
    let zone = if plan.naive { "" } else { " (UTC)" };
    bars::draw(
        &Bars {
            groups,
            bars,
            domain: (plan.domain[0], plan.domain[1]),
            format: &plan.format,
            axis_title: format!("{axis}{zone}"),
            legend_title: plan.color.as_deref(),
            legend,
            separate: !matches!(plan.end, End::Changes),
            shades: Vec::new(),
            warnings,
        },
        style,
    )
}
