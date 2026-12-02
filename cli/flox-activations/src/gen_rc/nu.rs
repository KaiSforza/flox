use std::io::Write;
use std::path::PathBuf;

use anyhow::Result;
use flox_core::activate::context::InvocationType;
use shell_gen::{GenerateShell, Shell};

use crate::gen_rc::Action;

/// Arguments for generating nushell startup commands
#[derive(Debug, Clone)]
pub struct NuStartupArgs {
    pub flox_activate_tracelevel: u32,
    pub add_sbin: bool,
    pub invocation_type: InvocationType,
    /// The activated environment's pointer as serialized in
    /// `_FLOX_ACTIVE_ENVIRONMENTS`, used to key its `_FLOX_INVOCATION_TYPES`
    /// entry.
    pub clean_up: Option<PathBuf>,
    pub env_pointer: String,
    pub register_hook: bool,
    pub flox_bin: String,
    pub set_prompt: bool,
}

pub fn generate_nu_profile_commands(
    action: &Action<NuStartupArgs>,
    writer: &mut impl Write,
) -> Result<()> {
    let mut stmts = vec![];

    // Enable tracing. (TODO: Removing for now because this isn't really the same in Nushell)
    // match action {
    //     Action::Activate { args: _, .. } => {},
    //     Action::Deactivate(_) => {},
    // }

    // Environment variables
    match action {
        Action::Activate { args, attach_diff } => {
            stmts.extend(attach_diff.generate_statements(args.invocation_type.is_in_place()));
        },
        Action::Deactivate(_ctx) => {},
    }

    // Don't know what these were doing
    match action {
        Action::Activate { args: _, .. } => {},
        Action::Deactivate(_ctx) => {},
    }

    // Record this activation in the shell's `_FLOX_INVOCATION_TYPES` map;
    // see the matching block in gen_rc/bash.rs for the design notes.
    match action {
        Action::Activate { args, .. } if !args.env_pointer.is_empty() => {},
        Action::Activate { .. } => {},
        Action::Deactivate(_ctx) => {},
    }

    // Version marker into `_FLOX_PROMPT_HOOK_VERSION`
    match action {
        Action::Activate { args, .. } => {
            if !matches!(
                args.invocation_type,
                InvocationType::Interactive | InvocationType::InPlace
            ) {}
        },
        Action::Deactivate(_) => {},
    }

    // Set up the prompt

    // Unsets. Happens after
    match action {
        Action::Activate { .. } => {},
        Action::Deactivate(_) => {
            stmts.push(
                "unset _activate_d _flox_activate_tracer _flox_activate_tracelevel;".to_stmt(),
            );
        },
    }

    for stmt in stmts {
        stmt.generate_with_newline(Shell::Nu, writer)?;
    }

    // Auto-activate hook registration/unregistration. Wrapped in an export-env
    // since the environment is getting modified here.
    match action {
        Action::Activate { args, .. } => {
            if args.register_hook
                && matches!(
                    args.invocation_type,
                    InvocationType::Interactive | InvocationType::InPlace
                )
            {
                write!(
                    writer,
                    "export-env {{ {} }}",
                    crate::hook::nu_hook(&args.flox_bin)
                )?;
            }
        },
        Action::Deactivate(_) => {},
    }

    Ok(())
}
