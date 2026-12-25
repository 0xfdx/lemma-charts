//! Print the lists that the website shows, as JSON: every drawing tool,
//! every built-in indicator and the limits of a script.
//!
//! ```sh
//! cargo run -q -p lemma-chart-core --example catalog > site/data/catalog.json
//! ```
//!
//! The website build compares this output with the saved file, so the
//! pages can not fall behind the engine.

use lemma_chart_core::drawings::TOOL_GROUPS;
use lemma_chart_core::indicators::plan::{MOST_LOOK_BACK, MOST_STEPS};
use lemma_chart_core::indicators::script::{
    BUILT_IN, MOST_INPUTS, MOST_LEVELS, MOST_PLOTS, MOST_SCRIPT_STEPS, MOST_SOURCE, PlotKind,
    SCRIPT_HELP, Scale, about_of, describe,
};
use lemma_chart_core::indicators::{MOST_INDICATORS, MOST_PANES, MOST_SCRIPTS};

/// A text as a JSON string.
fn text(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn list(items: Vec<String>, indent: &str) -> String {
    if items.is_empty() {
        return "[]".to_string();
    }
    format!(
        "[\n{indent}  {}\n{indent}]",
        items.join(&format!(",\n{indent}  "))
    )
}

fn tools() -> String {
    let groups = TOOL_GROUPS
        .iter()
        .map(|group| {
            let sections = group
                .sections
                .iter()
                .map(|section| {
                    let tools = section
                        .tools
                        .iter()
                        .map(|kind| {
                            let keys = kind.shortcut().map_or("", |(_, _, keys)| keys);
                            format!(
                                "{{\"number\": {}, \"name\": {}, \"about\": {}, \"keys\": {}, \"onePoint\": {}, \"freehand\": {}}}",
                                kind.number(),
                                text(kind.name()),
                                text(kind.about()),
                                text(keys),
                                kind.one_point(),
                                kind.freehand()
                            )
                        })
                        .collect();
                    format!(
                        "{{\"name\": {}, \"tools\": {}}}",
                        text(section.name),
                        list(tools, "        ")
                    )
                })
                .collect();
            format!(
                "{{\"name\": {}, \"sections\": {}}}",
                text(group.name),
                list(sections, "    ")
            )
        })
        .collect();
    list(groups, "  ")
}

fn indicators() -> String {
    let rows = BUILT_IN
        .iter()
        .map(|script| {
            let described = describe(script.source, &[]).expect("a built-in script must be valid");
            let inputs = described
                .inputs
                .iter()
                .map(|input| {
                    format!(
                        "{{\"name\": {}, \"start\": {}, \"least\": {}, \"most\": {}, \"whole\": {}}}",
                        text(&input.name),
                        input.start,
                        input.least,
                        input.most,
                        input.whole
                    )
                })
                .collect();
            let plots = described
                .plots
                .iter()
                .map(|plot| {
                    let kind = match plot.kind {
                        PlotKind::Line => "line",
                        PlotKind::Bars => "bars",
                        PlotKind::Histogram => "histogram",
                    };
                    format!("{{\"name\": {}, \"kind\": \"{kind}\"}}", text(&plot.name))
                })
                .collect();
            let signals = described
                .signals
                .iter()
                .map(|(label, _)| text(label))
                .collect::<Vec<_>>()
                .join(", ");
            let levels = described
                .levels
                .iter()
                .map(|level| level.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let place = match described.scale {
                Scale::Price => "\"price\"".to_string(),
                Scale::Fit => "\"pane\"".to_string(),
                Scale::Fixed(low, high) => format!("\"pane {low} to {high}\""),
            };
            let profile = described.has_profile();
            // The bars that must be there before every drawn line has a value.
            let warmup = described
                .plan
                .shown_warmups()
                .into_iter()
                .max()
                .unwrap_or(0);
            format!(
                "{{\n      \"name\": {},\n      \"title\": {},\n      \"label\": {},\n      \"about\": {},\n      \"place\": {place},\n      \"warmup\": {warmup},\n      \"inputs\": {},\n      \"plots\": {},\n      \"signals\": [{signals}],\n      \"levels\": [{levels}],\n      \"profile\": {profile},\n      \"source\": {}\n    }}",
                text(script.name),
                text(&described.title),
                text(&described.label()),
                text(&about_of(script.source)),
                list(inputs, "      "),
                list(plots, "      "),
                text(script.source)
            )
        })
        .collect();
    list(rows, "  ")
}

fn main() {
    println!("{{");
    println!("  \"tools\": {},", tools());
    println!("  \"indicators\": {},", indicators());
    println!("  \"limits\": {{");
    println!("    \"scriptCharacters\": {MOST_SOURCE},");
    println!("    \"scriptSteps\": {MOST_SCRIPT_STEPS},");
    println!("    \"planSteps\": {MOST_STEPS},");
    println!("    \"lookBackBars\": {MOST_LOOK_BACK},");
    println!("    \"inputs\": {MOST_INPUTS},");
    println!("    \"plots\": {MOST_PLOTS},");
    println!("    \"levels\": {MOST_LEVELS},");
    println!("    \"indicatorsOnChart\": {MOST_INDICATORS},");
    println!("    \"panes\": {MOST_PANES},");
    println!("    \"savedScripts\": {MOST_SCRIPTS}");
    println!("  }},");
    println!("  \"scriptHelp\": {}", text(SCRIPT_HELP));
    println!("}}");
}
