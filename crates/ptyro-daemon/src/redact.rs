//! The profile's secret values, which the knowledge base replaces before it keeps anything
//! (`ptyro_core::kb::redact`, SPEC §25.7).

/// The profile's secret values, with what to show instead (`<secret:NAME>`).
pub(crate) fn secrets(plan: &ptyro_agents::profile::Plan) -> Vec<(String, String)> {
    plan.set
        .iter()
        .zip(&plan.shown)
        .filter(|((_, real), (_, shown))| real != shown && real.len() >= 4)
        .map(|((_, real), (_, shown))| (real.clone(), shown.clone()))
        .collect()
}
