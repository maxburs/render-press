//! Draws a flame chart plan: each span as a bar labeled with its name, on
//! the row below its parent, with the bands of rows under a span whose
//! children overlap shaded under it, so each band reads as its own.

use super::FlamePlan;
use crate::draw::Style;
use crate::draw::bars::{self, Bar, Bars, Group, Shade};
use crate::draw::theme;
use crate::kit::scene::Scene;
use crate::plan::{End, Meaning};

pub(crate) fn draw(plan: &FlamePlan, warnings: &[String], style: &Style) -> Scene {
    let meaning = |key: Option<usize>| key.map_or(Meaning::Unknown, |k| plan.keys[k].meaning);
    let states = theme::states(style.theme, plan.spans.iter().map(|s| meaning(s.key)));
    let tops: Vec<Group> = plan
        .bands
        .iter()
        .filter(|b| b.parent.is_none())
        .map(|b| Group {
            label: None,
            rows: b.rows,
        })
        .collect();
    let groups = if tops.is_empty() {
        vec![Group {
            label: None,
            rows: plan.chart_rows,
        }]
    } else {
        tops
    };
    let bars = plan
        .spans
        .iter()
        .map(|span| Bar {
            row: span.row,
            start: span.start,
            end: span.end,
            color: states.color(meaning(span.key)),
            label: Some(span.name.as_str()),
            open: span.open,
        })
        .collect();
    let shades = plan
        .bands
        .iter()
        .filter_map(|band| {
            let parent = &plan.spans[band.parent?];
            Some(Shade {
                row: band.row,
                rows: band.rows,
                start: parent.start,
                end: parent.end,
            })
        })
        .collect();

    // Names get colors of their own with no legend; states get a legend.
    let mut legend = if plan.color.is_some() {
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
        legend
    } else {
        Vec::new()
    };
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
            separate: true,
            shades,
            warnings,
        },
        style,
    )
}
