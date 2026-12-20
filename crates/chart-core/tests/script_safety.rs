//! A script of the user must never leave the chart in a worse state than
//! before. These tests give the engine bad scripts and look at what stays.

use lemma_chart_core::{Bar, Chart};

fn chart_with_bars() -> Chart {
    let mut chart = Chart::new(800.0, 500.0, 1.0);
    let bars: Vec<Bar> = (0..300)
        .map(|i| {
            let price = 100.0 + (i as f64 * 0.37).sin() * 5.0;
            Bar {
                time: i * 60_000,
                open: price,
                high: price + 1.0,
                low: price - 1.0,
                close: price + 0.5,
                volume: 10.0,
            }
        })
        .collect();
    chart.set_bars(&bars);
    chart
}

const GOOD: &str = r#"indicator("Good"); plot(sma(close, 5));"#;

#[test]
fn a_script_with_a_mistake_is_refused_and_the_old_one_stays() {
    let mut chart = chart_with_bars();
    chart.set_script("mine", GOOD).unwrap();
    let id = chart.add_indicator("mine").unwrap();

    let error = chart
        .set_script("mine", "indicator(\"Bad\");\nplot(smaa(close, 5));")
        .unwrap_err();
    assert!(error.contains("Line 2"), "{error}");
    assert!(error.contains("sma"), "{error}");

    assert_eq!(chart.scripts()[0].text, GOOD);
    assert_eq!(chart.indicator_ids(), vec![id]);
}

#[test]
fn a_loop_that_never_ends_is_stopped() {
    let mut chart = chart_with_bars();
    let error = chart
        .set_script(
            "spin",
            "indicator(\"Spin\");\nlet i = 0;\nwhile true { i += 1; }\nplot(close);",
        )
        .unwrap_err();
    assert!(!error.is_empty());
    assert!(chart.scripts().is_empty());
}

#[test]
fn a_script_that_uses_itself_is_refused_and_the_old_one_stays() {
    let mut chart = chart_with_bars();
    chart.set_script("mine", GOOD).unwrap();
    let id = chart.add_indicator("mine").unwrap();

    let circle = "indicator(\"Circle\");\nplot(use_indicator(\"mine\")[0]);";
    assert!(
        chart.set_script("mine", circle).is_err(),
        "a script that uses itself must be refused"
    );
    assert_eq!(chart.scripts()[0].text, GOOD, "the old text is kept");
    assert_eq!(
        chart.indicator_ids(),
        vec![id],
        "the indicator stays on the chart"
    );
}

#[test]
fn two_scripts_that_use_each_other_are_refused() {
    let mut chart = chart_with_bars();
    chart.set_script("one", GOOD).unwrap();
    chart
        .set_script(
            "two",
            "indicator(\"Two\"); plot(use_indicator(\"one\")[0]);",
        )
        .unwrap();
    let id = chart.add_indicator("two").unwrap();

    let back = "indicator(\"One\"); plot(use_indicator(\"two\")[0]);";
    assert!(chart.set_script("one", back).is_err());
    assert_eq!(chart.indicator_ids(), vec![id]);
}

#[test]
fn a_script_that_is_too_long_is_refused() {
    let mut chart = chart_with_bars();
    let long = format!(
        "indicator(\"Long\");\n{}plot(close);",
        "// filler\n".repeat(3000)
    );
    assert!(chart.set_script("long", &long).is_err());
    assert!(chart.scripts().is_empty());
}

#[test]
fn many_edits_of_one_script_keep_one_indicator() {
    let mut chart = chart_with_bars();
    chart.set_script("mine", GOOD).unwrap();
    let id = chart.add_indicator("mine").unwrap();
    for length in 2..60 {
        let text = format!("indicator(\"Edit\"); plot(ema(close, {length}));");
        chart.set_script("mine", &text).unwrap();
    }
    assert_eq!(chart.scripts().len(), 1);
    assert_eq!(chart.indicator_ids(), vec![id]);
}
