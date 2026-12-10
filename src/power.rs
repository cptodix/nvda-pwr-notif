use std::process::Command;

pub struct GpuInfo {
    pub name: String,
    pub current_limit_w: Option<f32>,
    pub max_limit_w: Option<f32>,
    pub default_limit_w: Option<f32>,
}

pub fn poll() -> Result<Vec<GpuInfo>, String> {
    let names = run(&["--query-gpu=name", "--format=csv,noheader"])?;
    let dump = run(&["-q", "-d", "POWER"])?;

    let names: Vec<String> = names
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    let blocks = parse_power_blocks(&dump);

    if names.is_empty() || names.len() != blocks.len() {
        return Err("nvidia-smi returned unexpected output".into());
    }

    Ok(names
        .into_iter()
        .zip(blocks)
        .map(|(name, b)| GpuInfo {
            name,
            current_limit_w: b.current,
            max_limit_w: b.max,
            default_limit_w: b.default,
        })
        .collect())
}

fn run(args: &[&str]) -> Result<String, String> {
    let out = Command::new("nvidia-smi")
        .args(args)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "nvidia-smi not found".to_string()
            } else {
                format!("nvidia-smi could not be started: {e}")
            }
        })?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let first = stderr.lines().next().unwrap_or("unknown error").trim();
        return Err(format!("nvidia-smi error: {first}"));
    }
    String::from_utf8(out.stdout).map_err(|_| "nvidia-smi output was not valid UTF-8".into())
}

#[derive(Default)]
struct PowerBlock {
    current: Option<f32>,
    max: Option<f32>,
    default: Option<f32>,
}

fn parse_power_blocks(dump: &str) -> Vec<PowerBlock> {
    let mut blocks: Vec<PowerBlock> = Vec::new();
    let mut current: Option<PowerBlock> = None;

    for line in dump.lines() {
        let trimmed = line.trim();
        if is_gpu_header(trimmed) {
            if let Some(b) = current.take() {
                blocks.push(b);
            }
            current = Some(PowerBlock::default());
            continue;
        }
        if let Some(block) = current.as_mut()
            && let Some((key, value)) = trimmed.split_once(':')
        {
            let watts = parse_watts(value);
            match key.trim() {
                "Current Power Limit" => block.current = block.current.or(watts),
                "Max Power Limit" => block.max = block.max.or(watts),
                "Default Power Limit" => block.default = block.default.or(watts),
                _ => {}
            }
        }
    }
    if let Some(b) = current {
        blocks.push(b);
    }
    blocks
}

fn is_gpu_header(trimmed: &str) -> bool {
    trimmed.starts_with("GPU ")
        && trimmed.contains(':')
        && trimmed.contains('.')
        && !trimmed.starts_with("GPU Power")
}

fn parse_watts(value: &str) -> Option<f32> {
    value.trim().strip_suffix(" W")?.parse().ok()
}