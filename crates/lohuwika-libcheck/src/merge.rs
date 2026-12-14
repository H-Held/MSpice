// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! The `merge` command: combines libraries into one output directory.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use lohuwika_libformat::diag::{Diagnostics, Loc};
use lohuwika_libformat::library::{ConflictPolicy, LibrarySet, MergeRecord};
use lohuwika_libformat::part::{check_part_set, PartInfo};
use lohuwika_libformat::paths::lexically_normal;
use lohuwika_libformat::util::{display_path, json_escape, read_text};

use crate::check::{finish, path_join_display};
use crate::cli::{err, parse_options, usage_error, EXIT_OUTPUT};

/// Writes a text file, creating the parent directories.
fn write_text(path: &Path, text: &str) -> bool {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(path, text).is_ok()
}

/// Escapes a string for a TOML basic string (quotes and backslashes only).
fn toml_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        if c == '"' || c == '\\' {
            o.push('\\');
        }
        o.push(c);
    }
    o
}

/// `path` relative to `base`, with forward slashes.
fn relative_to(path: &str, base: &str) -> String {
    let p = lexically_normal(&path.replace('\\', "/"));
    let b = lexically_normal(&base.replace('\\', "/"));
    if b == "." {
        return p;
    }
    match p.strip_prefix(&format!("{b}/")) {
        Some(rest) => rest.to_string(),
        None => p,
    }
}

/// The `merge` command.
pub fn cmd_merge(args: &[String]) -> i32 {
    let o = match parse_options(args, true) {
        Ok(o) => o,
        Err(e) => return usage_error(&e),
    };
    if o.out.is_empty() {
        return usage_error("merge needs an output directory: -o <dir>");
    }
    if o.paths.len() < 2 {
        return usage_error("merge needs at least two library manifests");
    }
    let mut diags = Diagnostics::new();
    let mut libs = LibrarySet::new();
    let mut roots: Vec<usize> = Vec::new();
    for a in &o.paths {
        let mut p = PathBuf::from(a);
        let mut disp = display_path(a);
        if p.is_dir() {
            p.push("library.toml");
            disp = path_join_display(&disp, "library.toml");
        }
        if !p.is_file() {
            diags.report(
                "E0002",
                Loc::new(disp, 0, 0),
                "library manifest not found",
                "pass the path of a library.toml or its directory",
                1,
            );
            continue;
        }
        roots.push(libs.load(&mut diags, &p.to_string_lossy(), &disp));
    }
    let ordered = libs.order(&roots);
    let policy = match o.on_conflict.as_str() {
        "first" => ConflictPolicy::First,
        "last" => ConflictPolicy::Last,
        _ => ConflictPolicy::Error,
    };
    let mut records: Vec<MergeRecord> = Vec::new();
    let merged = libs.merge(&mut diags, &ordered, policy, &mut records);
    let ptrs: Vec<&PartInfo> = merged
        .values()
        .map(|mp| &libs.libs[mp.lib].parts[mp.part])
        .collect();
    check_part_set(&ptrs, &mut diags, false, true);
    diags.finalize();
    if diags.errors() > 0 || (o.deny_warnings && diags.warnings() > 0) {
        let rc = finish(&mut diags, libs.files_read(), &o);
        err("merge: nothing written because of the errors above\n");
        return rc;
    }

    let out = PathBuf::from(&o.out);
    if out.join("library.toml").exists() && !o.force {
        err(&format!(
            "lohuwika-libcheck: `{}/library.toml` already exists; use --force to overwrite\n",
            display_path(&o.out)
        ));
        return EXIT_OUTPUT;
    }

    // one output directory per library, unique names
    let mut subdir: BTreeMap<usize, String> = BTreeMap::new();
    let mut used: BTreeSet<String> = BTreeSet::new();
    for &l in &ordered {
        let base = if libs.libs[l].name.is_empty() {
            "library".to_string()
        } else {
            libs.libs[l].name.clone()
        };
        let mut name = base.clone();
        let mut i = 2;
        while used.contains(&name) {
            name = format!("{base}-{i}");
            i += 1;
        }
        used.insert(name.clone());
        subdir.insert(l, name);
    }

    let mut part_paths: Vec<String> = Vec::new();
    let mut report_parts = String::new();
    for (id, mp) in &merged {
        let lib = &libs.libs[mp.lib];
        let part = &lib.parts[mp.part];
        let src = PathBuf::from(&part.path);
        let rel_in_lib = relative_to(&part.path, &lib.dir);
        let rel_out = format!(
            "{}/{}",
            subdir.get(&mp.lib).map_or("library", String::as_str),
            rel_in_lib
        );
        let dst = out.join(&rel_out);
        let content = read_text(&src);
        match content {
            Some(c) if write_text(&dst, &c) => {}
            _ => {
                err(&format!(
                    "lohuwika-libcheck: cannot write `{}`\n",
                    path_join_display(&o.out, &rel_out)
                ));
                return EXIT_OUTPUT;
            }
        }
        for df in &part.data_files {
            let dsrc = src
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default()
                .join(df);
            let ddst = dst
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default()
                .join(df);
            let dc = read_text(&dsrc);
            match dc {
                Some(c) if write_text(&ddst, &c) => {}
                _ => {
                    err(&format!(
                        "lohuwika-libcheck: cannot write `{}`\n",
                        display_path(&ddst.to_string_lossy())
                    ));
                    return EXIT_OUTPUT;
                }
            }
        }
        part_paths.push(rel_out.clone());
        if !report_parts.is_empty() {
            report_parts.push_str(",\n");
        }
        report_parts.push_str(&format!(
            "    {{\"id\": \"{}\", \"library\": \"{}\", \"file\": \"{}\"}}",
            json_escape(id),
            json_escape(&lib.name),
            json_escape(&rel_out)
        ));
    }
    part_paths.sort();

    let mut sources = String::new();
    let mut report_libs = String::new();
    let mut license = ordered.first().map_or_else(
        || "CC-BY-4.0".to_string(),
        |&l| libs.libs[l].license.clone(),
    );
    for &l in &ordered {
        let lib = &libs.libs[l];
        if !sources.is_empty() {
            sources.push_str(", ");
        }
        sources.push_str(&format!("{} {}", lib.name, lib.version));
        if !report_libs.is_empty() {
            report_libs.push_str(",\n");
        }
        report_libs.push_str(&format!(
            "    {{\"name\": \"{}\", \"version\": \"{}\", \"manifest\": \"{}\", \"license\": \"{}\"}}",
            json_escape(&lib.name),
            json_escape(&lib.version),
            json_escape(&lib.manifest_display),
            json_escape(&lib.license)
        ));
        if lib.license != license {
            license = "CC-BY-4.0".to_string();
        }
    }

    let mut manifest = format!(
        "# SPDX-License-Identifier: {license}\n# Generated by lohuwika-libcheck merge.\n\
         format_version = \"0.1\"\n\n[library]\nname = \"merged\"\nversion = \"0.0.0\"\n\
         description = \"Merged from: {}\"\nlicense = \"{license}\"\nparts = [\n",
        toml_escape(&sources)
    );
    for pp in &part_paths {
        manifest.push_str(&format!("  \"{}\",\n", toml_escape(pp)));
    }
    manifest.push_str("]\n");

    let mut recs = String::new();
    for r in &records {
        if !recs.is_empty() {
            recs.push_str(",\n");
        }
        recs.push_str(&format!(
            "    {{\"id\": \"{}\", \"kept\": \"{}\", \"dropped\": \"{}\", \"reason\": \"{}\"}}",
            json_escape(&r.id),
            json_escape(&r.kept_library),
            json_escape(&r.dropped_library),
            json_escape(&r.reason)
        ));
    }
    let report = format!(
        "{{\n  \"schema\": \"lohuwika-merge-report/1\",\n  \"libraries\": [\n{report_libs}\n  ],\n  \"parts\": [\n{report_parts}\n  ],\n  \"replaced\": [\n{recs}\n  ]\n}}\n"
    );
    if !write_text(&out.join("library.toml"), &manifest)
        || !write_text(&out.join("MERGE_REPORT.json"), &report)
    {
        err(&format!(
            "lohuwika-libcheck: cannot write into `{}`\n",
            display_path(&o.out)
        ));
        return EXIT_OUTPUT;
    }
    let rc = finish(&mut diags, libs.files_read(), &o);
    err(&format!(
        "merge: wrote {} parts to {}\n",
        merged.len(),
        display_path(&o.out)
    ));
    for r in &records {
        err(&format!(
            "  {}: kept {}, dropped {} ({})\n",
            r.id, r.kept_library, r.dropped_library, r.reason
        ));
    }
    rc
}
