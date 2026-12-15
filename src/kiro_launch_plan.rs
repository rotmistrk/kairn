//! What `M-x kiro` does with a name: which conversation to resume and which agent.

use crate::kiro_registry::KiroTabRegistry;

/// The conversation and agent a new Kiro tab starts with.
#[derive(Debug, PartialEq, Eq)]
pub struct LaunchPlan {
    /// Resume this session (`--resume-id`); `None` starts a fresh conversation.
    resume: Option<String>,
    /// The session id came from the user's own `--resume-id`, already in the arguments.
    explicit_resume: bool,
    /// The agent to patch and run (source name, not `kairn-<name>`).
    agent: String,
}

impl LaunchPlan {
    /// Decide for tab `name`. A closed entry of that name with a session is
    /// resumed unless `fresh` (`--new`); an explicit `--resume-id` or `--agent`
    /// in `args` wins.
    pub fn for_name(registry: &KiroTabRegistry, name: &str, fresh: bool, args: &[&str]) -> Self {
        let saved = registry.entry(name).filter(|e| !e.open && !fresh);
        let explicit = option_value(args, "--resume-id");
        let resume = explicit.clone().or_else(|| saved.and_then(|e| e.session_id.clone()));
        let saved_agent = saved.and_then(|e| e.agent.as_deref()).map(source_agent);
        let agent = option_value(args, "--agent")
            .or(saved_agent)
            .unwrap_or_else(|| "kairn".to_string());
        Self {
            resume,
            explicit_resume: explicit.is_some(),
            agent,
        }
    }

    pub fn resume(&self) -> Option<&str> {
        self.resume.as_deref()
    }

    /// The saved session the plan resumes (not one given with `--resume-id`).
    pub fn saved_resume(&self) -> Option<&str> {
        self.resume.as_deref().filter(|_| !self.explicit_resume)
    }

    /// Start fresh after all (the saved session is gone).
    pub fn drop_saved_resume(&mut self) {
        if !self.explicit_resume {
            self.resume = None;
        }
    }

    pub fn agent(&self) -> &str {
        &self.agent
    }

    /// Arguments kairn adds so Kiro resumes the planned conversation.
    pub fn resume_args(&self) -> Vec<String> {
        match (&self.resume, self.explicit_resume) {
            (Some(id), false) => vec!["--resume-id".to_string(), id.clone()],
            _ => Vec::new(),
        }
    }
}

/// The agent's own name for a saved `kairn-<name>` (the patched copy).
fn source_agent(saved: &str) -> String {
    saved.strip_prefix("kairn-").unwrap_or(saved).to_string()
}

/// The value of `--opt=VALUE` or `--opt VALUE` in `args`.
pub fn option_value(args: &[&str], opt: &str) -> Option<String> {
    let with_eq = format!("{opt}=");
    for (i, arg) in args.iter().enumerate() {
        if let Some(v) = arg.strip_prefix(&with_eq) {
            return Some(v.to_string()).filter(|v| !v.is_empty());
        }
        if *arg == opt {
            return args.get(i + 1).map(|v| v.to_string()).filter(|v| !v.starts_with("--"));
        }
    }
    None
}

#[cfg(test)]
#[path = "kiro_launch_plan_tests.rs"]
mod tests;
