//! Runs cargo formatting across the workspace or affected crates.

use taskit_types::error::TaskitError;
use xshell::cmd;

use crate::ctx::Ctx;

/// Run Rust formatting checks or writes, optionally scoped to affected crates.
pub fn run(ctx: &Ctx, check: bool, affected: bool) -> Result<(), TaskitError> {
    let sh = &ctx.sh;
    let ws = ctx.ws();
    if affected {
        let crates = crate::affected::detect(sh, ws)?;
        if crates.is_empty() {
            taskit_output::taskit_skip!("No affected crates detected, skipping.");
            return Ok(());
        }
        for crate_dir in &crates {
            let pkg = crate::affected::pkg_name(crate_dir, ws);
            if check {
                ctx.run(cmd!(sh, "cargo fmt -p {pkg} -- --check"))?;
            } else {
                ctx.run(cmd!(sh, "cargo fmt -p {pkg}"))?;
            }
        }
        return Ok(());
    }
    if check {
        ctx.run(cmd!(sh, "cargo fmt --all -- --check"))?;
    } else {
        ctx.run(cmd!(sh, "cargo fmt --all"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskit_types::config::Config;
    use taskit_types::output_format::OutputFormat;

    fn dry_ctx() -> Ctx {
        Ctx::new(
            xshell::Shell::new().expect("shell"),
            std::path::PathBuf::from("."),
            Config::default(),
            true,
            OutputFormat::Human,
        )
    }

    #[test]
    fn dry_run_check_all() {
        let ctx = dry_ctx();
        run(&ctx, true, false).expect("dry-run fmt --check should succeed");
    }

    #[test]
    fn dry_run_format_all() {
        let ctx = dry_ctx();
        run(&ctx, false, false).expect("dry-run fmt should succeed");
    }

    /// A throwaway repo whose `origin/main` ref points at its first commit, with one
    /// commit on top. The affected-crate diff then runs without any remote, so the test
    /// behaves the same on a fresh CI checkout as on a developer machine.
    fn repo_with_origin_main() -> (tempfile::TempDir, Ctx) {
        let dir = tempfile::tempdir().expect("tempdir");
        let sh = xshell::Shell::new().expect("shell");
        sh.change_dir(dir.path());
        let git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .args(["-c", "core.hooksPath=", "-c", "user.name=t"])
                .args(["-c", "user.email=t@example.com"])
                .args(args)
                .current_dir(dir.path())
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?} failed");
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["commit", "-q", "--allow-empty", "-m", "base"]);
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&["commit", "-q", "--allow-empty", "-m", "change"]);
        let ctx = Ctx::new(
            sh,
            dir.path().to_path_buf(),
            Config::default(),
            true,
            OutputFormat::Human,
        );
        (dir, ctx)
    }

    #[test]
    fn dry_run_check_affected() {
        let (_dir, ctx) = repo_with_origin_main();
        run(&ctx, true, true).expect("dry-run fmt --check --affected should succeed");
    }

    #[test]
    fn dry_run_format_affected() {
        let (_dir, ctx) = repo_with_origin_main();
        run(&ctx, false, true).expect("dry-run fmt --affected should succeed");
    }
}
