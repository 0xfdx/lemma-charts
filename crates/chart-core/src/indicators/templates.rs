//! Indicator templates: the indicators of a chart, with their settings, to
//! put on this chart again later or on another chart.
use super::*;

impl Chart {
    /// Put the indicators of a template on the chart. With `add` false
    /// they take the place of the indicators the chart has. With `add` true
    /// they are added, and one that is on the chart with the same settings
    /// is left out.
    ///
    /// Either all of them go on, or none: when one can not, nothing
    /// changes and the answer is a message that says why. Otherwise the
    /// answer is how many were put on.
    pub fn apply_indicator_template(
        &mut self,
        specs: &[IndicatorSpec],
        add: bool,
    ) -> Result<usize, String> {
        if self.read_only() {
            return Err("This chart can not be changed.".into());
        }
        if specs.is_empty() || !specs_ok(specs) {
            return Err("This template has no indicators that can be used.".into());
        }
        let current = &self.indicators;
        let kept = if add { current.list.len() } else { 0 };
        let panes_kept = if add { current.lower_groups().len() } else { 0 };
        // The panes of the template, by their number in it. An indicator
        // with a pane and no number gets a pane of its own.
        let mut panes: Vec<u64> = Vec::new();
        let mut pending: Vec<OnChart> = Vec::new();
        for (place, spec) in specs.iter().enumerate() {
            let id = current.last_id + 1 + pending.len() as u32;
            let mut made = current
                .make(id, spec)
                .map_err(|why| format!("The template can not use “{}”. {why}", spec.script))?;
            if !spec.inputs.is_empty() && made.spec.inputs != spec.inputs {
                return Err(format!(
                    "The saved settings of {} do not fit its script now.",
                    made.described.title
                ));
            }
            let same = |other: &OnChart| {
                other.spec.script == made.spec.script && other.spec.inputs == made.spec.inputs
            };
            if (add && current.list.iter().any(same)) || pending.iter().any(same) {
                continue;
            }
            if made.has_pane() {
                let key = match spec.pane {
                    Some(0) => None,
                    Some(pane) => Some(pane as u64),
                    None => Some(u64::from(u32::MAX) + 1 + place as u64),
                };
                match key {
                    None => made.seat(0),
                    Some(key) => {
                        let at = match panes.iter().position(|kept| *kept == key) {
                            Some(at) => at,
                            None => {
                                panes.push(key);
                                panes.len() - 1
                            }
                        };
                        made.seat(current.last_group + 1 + at as u32);
                    }
                }
            } else {
                made.seat(0);
            }
            pending.push(made);
        }
        if pending.is_empty() {
            return Err("All of these indicators are on the chart already.".into());
        }
        if kept + pending.len() > MOST_INDICATORS || panes_kept + panes.len() > MOST_PANES {
            return Err(format!(
                "A chart holds at most {MOST_INDICATORS} indicators and {MOST_PANES} panes under the price. Remove some first."
            ));
        }
        let count = pending.len();
        let target = &mut self.indicators;
        target.trial = None;
        target.drag = None;
        if !add {
            target.list.clear();
        }
        target.last_group += panes.len() as u32;
        target.last_id += count as u32;
        target.list.extend(pending);
        target.changed = true;
        self.sync_panes();
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_keeps_panes_and_changes_all_or_nothing() {
        let mut chart = Chart::new(1200., 800., 1.);
        let rsi = chart.add_indicator("rsi").unwrap();
        let stochastic = chart.add_indicator("stochastic").unwrap();
        assert!(chart.move_indicator(stochastic, Place::With(rsi)));
        chart.add_indicator("sma").unwrap();
        let saved = chart.indicator_specs();
        chart.set_indicators(&[]);
        let ema = chart.add_indicator("ema").unwrap();
        let before = chart.indicator_ids();
        let mut broken = saved.clone();
        broken[1].script = "missing".into();
        assert!(chart.apply_indicator_template(&broken, false).is_err());
        assert_eq!(chart.indicator_ids(), before, "nothing changed");
        assert_eq!(chart.apply_indicator_template(&saved, false), Ok(3));
        assert!(!chart.indicator_ids().contains(&ema));
        assert_eq!(chart.indicator_specs(), saved);
        assert_eq!(
            chart.lower_panes().len(),
            1,
            "RSI and Stochastic share a pane"
        );
        // Added again: every one is on the chart already.
        assert!(chart.apply_indicator_template(&saved, true).is_err());
        assert_eq!(chart.indicator_specs(), saved);
    }

    #[test]
    fn adding_a_template_keeps_the_indicators_of_the_chart() {
        let mut chart = Chart::new(1200., 800., 1.);
        let ema = chart.add_indicator("ema").unwrap();
        let template = [
            IndicatorSpec {
                script: "rsi".into(),
                ..IndicatorSpec::default()
            },
            IndicatorSpec {
                script: "sma".into(),
                inputs: vec![50.],
                ..IndicatorSpec::default()
            },
        ];
        assert_eq!(chart.apply_indicator_template(&template, true), Ok(2));
        let ids = chart.indicator_ids();
        assert_eq!(ids[0], ema);
        let specs = chart.indicator_specs();
        assert_eq!(specs[1].pane, Some(1), "RSI gets a pane of its own");
        assert_eq!(specs[2].inputs, [50.]);
        // A value the script can not take is not changed into another one.
        let wrong = [IndicatorSpec {
            script: "sma".into(),
            inputs: vec![-4.],
            ..IndicatorSpec::default()
        }];
        assert!(chart.apply_indicator_template(&wrong, true).is_err());
        // Too many: nothing is added.
        let many = vec![
            IndicatorSpec {
                script: "volume".into(),
                ..IndicatorSpec::default()
            },
            IndicatorSpec {
                script: "macd".into(),
                ..IndicatorSpec::default()
            },
            IndicatorSpec {
                script: "atr".into(),
                ..IndicatorSpec::default()
            },
            IndicatorSpec {
                script: "stochastic".into(),
                ..IndicatorSpec::default()
            },
        ];
        assert!(chart.apply_indicator_template(&many, true).is_err());
        assert_eq!(chart.indicator_ids(), ids);
    }
}
