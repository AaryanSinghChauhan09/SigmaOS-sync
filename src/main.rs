// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `sync` port — faithful to GNU coreutils
//! sync: getopt_long "df" (permuting, --help/--version), -d/-f
//! conflict and missing-operand checks, MODE_SYNC/MODE_FILE/
//! MODE_DATA/MODE_FILE_SYSTEM selection, per-file diagnostics.
#![forbid(unsafe_code)]

use sigmaos_sync::{lc_messages_is_en, sync_all, sync_arg, SyncMode};
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn prog() -> Vec<u8> {
    env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"sync".to_vec())
}

fn usage_full(p: &[u8], en_locale: bool) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" [OPTION] [FILE]...\nSynchronize cached writes to persistent storage\n\nIf one or more files are specified, sync only them,\nor their containing file systems.\n\n  -d, --data             sync only file data, no unneeded metadata\n  -f, --file-system      sync the file systems that contain the files\n      --help        display this help and exit\n      --version     output version information and exit\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n");
    if !en_locale {
        v.extend_from_slice(
            b"Report any translation bugs to <https://translationproject.org/team/>\n",
        );
    }
    v.extend_from_slice(b"Full documentation <https://www.gnu.org/software/coreutils/sync>\nor available locally via: info '(coreutils) sync invocation'\n");
    v
}

fn version() -> &'static str {
    "sync (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by Jim Meyering and Giuseppe Scrivano.\n"
}

fn try_help(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"Try '");
    out.extend_from_slice(p);
    out.extend_from_slice(b" --help' for more information.\n");
    out
}

fn opt_error(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    let _ = err.write_all(&try_help(p));
    ExitCode::FAILURE
}

/// error(EXIT_FAILURE, 0, msg): prog: msg\n — no try-help line.
fn fatal(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();

    // getopt_long "df" + longopts {data→d, file-system→f, help,
    // version}; GNU permutation.
    const LNAME: [&str; 4] = ["data", "file-system", "help", "version"];
    // 'd'/'f' collide with short opts; help/version get sentinels.
    const LVAL: [u8; 4] = [b'd', b'f', 0, 1];

    let mut arg_data = false;
    let mut arg_file_system = false;
    let mut operands: Vec<&[u8]> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == b"--" {
            operands.extend(args[i + 1..].iter().map(|x| x.as_slice()));
            break;
        }
        if a.len() >= 2 && a[0] == b'-' && a[1] == b'-' {
            let rest = &a[2..];
            let eqpos = rest.iter().position(|&b| b == b'=');
            let name = match eqpos {
                Some(pos) => &rest[..pos],
                None => rest,
            };
            let chosen = if let Some(k) = LNAME.iter().position(|n| n.as_bytes() == name) {
                Some(k)
            } else {
                let m: Vec<usize> = LNAME
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.as_bytes().starts_with(name))
                    .map(|(i, _)| i)
                    .collect();
                if m.len() == 1 {
                    Some(m[0])
                } else if m.is_empty() {
                    None
                } else {
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"option '--");
                    msg.extend_from_slice(rest);
                    msg.extend_from_slice(b"' is ambiguous; possibilities: ");
                    for (j, &idx) in m.iter().enumerate() {
                        if j > 0 {
                            msg.push(b' ');
                        }
                        msg.extend_from_slice(b"'--");
                        msg.extend_from_slice(LNAME[idx].as_bytes());
                        msg.push(b'\'');
                    }
                    return opt_error(&p, &msg);
                }
            };
            let k = match chosen {
                Some(k) => k,
                None => {
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"unrecognized option '--");
                    msg.extend_from_slice(rest);
                    msg.push(b'\'');
                    return opt_error(&p, &msg);
                }
            };
            if eqpos.is_some() {
                let mut msg = Vec::new();
                msg.extend_from_slice(b"option '--");
                msg.extend_from_slice(LNAME[k].as_bytes());
                msg.extend_from_slice(b"' doesn't allow an argument");
                return opt_error(&p, &msg);
            }
            match LVAL[k] {
                b'd' => arg_data = true,
                b'f' => arg_file_system = true,
                0 => {
                    let mut out = io::stdout().lock();
                    let _ = out.write_all(&usage_full(&p, lc_messages_is_en()));
                    return ExitCode::SUCCESS;
                }
                _ => {
                    let mut out = io::stdout().lock();
                    let _ = out.write_all(version().as_bytes());
                    return ExitCode::SUCCESS;
                }
            }
            i += 1;
            continue;
        }
        if a.len() >= 2 && a[0] == b'-' {
            // short cluster over "df"
            let mut j = 1;
            while j < a.len() {
                match a[j] {
                    b'd' => arg_data = true,
                    b'f' => arg_file_system = true,
                    c => {
                        let mut msg = Vec::new();
                        msg.extend_from_slice(b"invalid option -- '");
                        msg.push(c);
                        msg.push(b'\'');
                        return opt_error(&p, &msg);
                    }
                }
                j += 1;
            }
            i += 1;
            continue;
        }
        operands.push(a.as_slice());
        i += 1;
    }

    let args_specified = !operands.is_empty();

    if arg_data && arg_file_system {
        return fatal(&p, b"cannot specify both --data and --file-system");
    }
    if !args_specified && arg_data {
        return fatal(&p, b"--data needs at least one argument");
    }

    // Linux has syncfs(2): MODE_FILE_SYSTEM reachable.
    let mode = if !args_specified {
        SyncMode::Sync
    } else if arg_file_system {
        SyncMode::FileSystem
    } else if !arg_data {
        SyncMode::File
    } else {
        SyncMode::Data
    };

    if mode == SyncMode::Sync {
        sync_all();
        return ExitCode::SUCCESS;
    }

    let mut ok = true;
    let mut err = io::stderr().lock();
    for f in &operands {
        let (file_ok, e) = sync_arg(mode, f, &p);
        let _ = err.write_all(&e);
        ok &= file_ok;
    }
    let _ = err.flush();
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
