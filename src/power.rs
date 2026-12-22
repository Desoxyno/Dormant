use crate::config::DRY_RUN;

#[derive(Debug, PartialEq, Eq)]
pub enum SleepMode {
    S2Idle,
    Shallow,
    Deep,
}

pub fn get_supported_states() -> Result<Vec<String>, std::io::Error> {
    let supported_states = std::fs::read_to_string("/sys/power/state")?;

    return Ok(supported_states.split_whitespace().map(str::to_string).collect::<Vec<String>>());
}

pub fn get_sleep_mode() -> Result<SleepMode, Box<dyn std::error::Error>> {
    let states = std::fs::read_to_string("/sys/power/mem_sleep")?;

    let mut states_parsed = states.split_whitespace();

    let current_state = states_parsed.find(|state| state.starts_with('[')).ok_or("Sleep mode not found")?.trim_matches(['[', ']']);

    match current_state {
        "deep" => Ok(SleepMode::Deep),
        "shallow" => Ok(SleepMode::Shallow),
        "s2idle" => Ok(SleepMode::S2Idle),
        _ => Err("Unknown sleep mode".into())
    }

}

pub fn suspend() -> Result<(), Box<dyn std::error::Error>> {
    if DRY_RUN {
        tracing::info!("[DRY RUN] System suspension simulated");
        return Ok(())
    }

    if get_supported_states()?.iter().any(|state| state == "mem") {
        std::fs::write("/sys/power/state", "mem")?;
    }
    else {
        return Err("System does not support suspend-to-RAM".into());
    }

    return Ok(())
}