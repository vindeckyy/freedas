use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Generates a shell completion script by introspecting a `clap::Command` tree.
///
/// Supported shells (case-insensitive): `bash`, `zsh`, `fish`, `powershell`
/// (alias `pwsh`), and `elvish`.
pub fn generate(cmd: &clap::Command, shell: &str, bin_names: &[&str]) -> Result<String, String> {
    let shell_kind = ShellKind::parse(shell)?;
    let mut built = cmd.clone();
    built.build();

    let mut next_id = 0usize;
    let root = collect_node(&built, &mut next_id);
    let bins = resolve_bin_names(&built, bin_names);

    Ok(match shell_kind {
        ShellKind::Bash => render_bash(&root, &bins),
        ShellKind::Zsh => render_zsh(&root, &bins),
        ShellKind::Fish => render_fish(&root, &bins),
        ShellKind::PowerShell => render_powershell(&root, &bins),
        ShellKind::Elvish => render_elvish(&root, &bins),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShellKind {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Elvish,
}

impl ShellKind {
    pub(crate) fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("bash") {
            Ok(Self::Bash)
        } else if trimmed.eq_ignore_ascii_case("zsh") {
            Ok(Self::Zsh)
        } else if trimmed.eq_ignore_ascii_case("fish") {
            Ok(Self::Fish)
        } else if trimmed.eq_ignore_ascii_case("powershell") || trimmed.eq_ignore_ascii_case("pwsh")
        {
            Ok(Self::PowerShell)
        } else if trimmed.eq_ignore_ascii_case("elvish") {
            Ok(Self::Elvish)
        } else {
            Err(format!(
                "unsupported shell '{trimmed}'; expected one of: bash, zsh, fish, powershell, elvish"
            ))
        }
    }
}

#[derive(Debug, Clone)]
struct PossibleVal {
    name: String,
    help: String,
}

#[derive(Debug, Clone)]
struct OptSpec {
    longs: Vec<String>,
    shorts: Vec<char>,
    help: String,
    value_name: String,
    takes_values: bool,
    requires_value: bool,
    repeatable: bool,
    possible_values: Vec<PossibleVal>,
    value_hint: clap::ValueHint,
}

impl OptSpec {
    fn all_flags(&self) -> Vec<String> {
        let mut out = Vec::with_capacity(self.longs.len() + self.shorts.len());
        for l in &self.longs {
            out.push(format!("--{l}"));
        }
        for s in &self.shorts {
            out.push(format!("-{s}"));
        }
        out
    }

    fn all_long_flags(&self) -> Vec<String> {
        self.longs.iter().map(|l| format!("--{l}")).collect()
    }
}

#[derive(Debug, Clone)]
struct PosSpec {
    name: String,
    multiple: bool,
    possible_values: Vec<PossibleVal>,
    value_hint: clap::ValueHint,
}

#[derive(Debug, Clone)]
struct CmdNode {
    id: usize,
    name: String,
    aliases: Vec<String>,
    about: String,
    options: Vec<OptSpec>,
    positionals: Vec<PosSpec>,
    subcommands: Vec<CmdNode>,
}

impl CmdNode {
    fn all_names(&self) -> Vec<String> {
        let mut names = Vec::with_capacity(1 + self.aliases.len());
        names.push(self.name.clone());
        names.extend(self.aliases.iter().cloned());
        names
    }

    fn flatten<'a>(&'a self, out: &mut Vec<&'a CmdNode>) {
        out.push(self);
        for sub in &self.subcommands {
            sub.flatten(out);
        }
    }
}

fn resolve_bin_names(cmd: &clap::Command, bin_names: &[&str]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in bin_names {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
            out.push(trimmed.to_string());
        }
    }
    if out.is_empty() {
        let fallback = cmd
            .get_bin_name()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| cmd.get_name());
        let name = if fallback.is_empty() { "app" } else { fallback };
        out.push(name.to_string());
    }
    out
}

fn single_line(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn sanitize_ident(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "app".to_string()
    } else if out.as_bytes()[0].is_ascii_digit() {
        format!("_{out}")
    } else {
        out
    }
}

fn collect_possible_values(arg: &clap::Arg) -> Vec<PossibleVal> {
    arg.get_possible_values()
        .into_iter()
        .filter(|pv| !pv.is_hide_set())
        .map(|pv| PossibleVal {
            name: single_line(pv.get_name()),
            help: pv
                .get_help()
                .map(|h| single_line(&h.to_string()))
                .unwrap_or_default(),
        })
        .collect()
}

fn collect_node(cmd: &clap::Command, next_id: &mut usize) -> CmdNode {
    let id = *next_id;
    *next_id += 1;

    let name = cmd.get_name().to_string();
    let aliases = cmd
        .get_visible_aliases()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    let about = cmd
        .get_about()
        .or_else(|| cmd.get_long_about())
        .map(|s| single_line(&s.to_string()))
        .unwrap_or_default();

    let mut options = Vec::new();
    for arg in cmd.get_arguments() {
        if arg.is_positional() || arg.is_hide_set() {
            continue;
        }
        let mut longs = Vec::new();
        if let Some(long) = arg.get_long() {
            longs.push(long.to_string());
        }
        if let Some(vis) = arg.get_visible_aliases() {
            for alias in vis {
                longs.push(alias.to_string());
            }
        }
        let mut shorts = Vec::new();
        if let Some(short) = arg.get_short() {
            shorts.push(short);
        }
        if let Some(vis) = arg.get_visible_short_aliases() {
            shorts.extend(vis);
        }
        if longs.is_empty() && shorts.is_empty() {
            continue;
        }

        let num_args = arg.get_num_args();
        let takes_values =
            arg.get_action().takes_values() && num_args.map(|r| r.takes_values()).unwrap_or(true);
        let requires_value = takes_values
            && !arg.is_require_equals_set()
            && num_args.map(|r| r.min_values() > 0).unwrap_or(true);
        let repeatable = matches!(
            arg.get_action(),
            clap::ArgAction::Append | clap::ArgAction::Count
        );
        let help = arg
            .get_help()
            .or_else(|| arg.get_long_help())
            .map(|s| single_line(&s.to_string()))
            .unwrap_or_default();
        let value_name = arg
            .get_value_names()
            .and_then(|names| names.first())
            .map(|n| single_line(n.as_str()))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| arg.get_id().as_str().to_ascii_uppercase());

        options.push(OptSpec {
            longs,
            shorts,
            help,
            value_name,
            takes_values,
            requires_value,
            repeatable,
            possible_values: collect_possible_values(arg),
            value_hint: arg.get_value_hint(),
        });
    }

    let mut positionals = Vec::new();
    for arg in cmd.get_positionals() {
        if arg.is_hide_set() {
            continue;
        }
        let pos_name = arg
            .get_value_names()
            .and_then(|names| names.first())
            .map(|n| single_line(n.as_str()))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| arg.get_id().as_str().to_ascii_uppercase());
        let multiple = arg
            .get_num_args()
            .map(|r| r.max_values() > 1)
            .unwrap_or(false);
        positionals.push(PosSpec {
            name: pos_name,
            multiple,
            possible_values: collect_possible_values(arg),
            value_hint: arg.get_value_hint(),
        });
    }

    let mut subcommands = Vec::new();
    for sub in cmd.get_subcommands() {
        if sub.is_hide_set() {
            continue;
        }
        subcommands.push(collect_node(sub, next_id));
    }

    CmdNode {
        id,
        name,
        aliases,
        about,
        options,
        positionals,
        subcommands,
    }
}

fn push_sq(out: &mut String, raw: &str, sq_esc: &str, esc_backslash: bool) {
    out.push('\'');
    for ch in raw.chars() {
        if ch == '\'' {
            out.push_str(sq_esc);
        } else if esc_backslash && ch == '\\' {
            out.push_str("\\\\");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
}

fn posix_sq(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    push_sq(&mut out, raw, "'\\''", false);
    out
}

fn push_quoted_list(buf: &mut String, items: &[String]) {
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            buf.push(' ');
        }
        push_sq(buf, item, "'\\''", false);
    }
}

fn node_sub_and_pos_words(node: &CmdNode) -> Vec<String> {
    let mut words = Vec::new();
    for sub in &node.subcommands {
        words.extend(sub.all_names());
    }
    for pos in &node.positionals {
        for pv in &pos.possible_values {
            words.push(pv.name.clone());
        }
    }
    words
}

fn node_flag_words(node: &CmdNode) -> Vec<String> {
    let mut words = Vec::new();
    for opt in &node.options {
        words.extend(opt.all_flags());
    }
    words
}

fn emit_bash_pv_cases(
    out: &mut String,
    nodes: &[&CmdNode],
    ns: &str,
    indent: &str,
    longs_only: bool,
) {
    for node in nodes {
        for opt in &node.options {
            let no_file_fallback = opt.value_hint == clap::ValueHint::Other;
            if !opt.takes_values || (opt.possible_values.is_empty() && !no_file_fallback) {
                continue;
            }
            let flags = if longs_only {
                opt.all_long_flags()
            } else {
                opt.all_flags()
            };
            if flags.is_empty() {
                continue;
            }
            out.push_str(indent);
            for (idx, f) in flags.iter().enumerate() {
                if idx > 0 {
                    out.push('|');
                }
                let _ = write!(out, "{}:", node.id);
                push_sq(out, f, "'\\''", false);
            }
            if opt.possible_values.is_empty() {
                out.push_str(") return 0 ;;\n");
                continue;
            }
            if longs_only {
                let _ = write!(out, ") {ns}_match_eq \"$eq_flag\" \"$eq_val\" ");
            } else {
                let _ = write!(out, ") {ns}_match \"$cur\" ");
            }
            for (idx, pv) in opt.possible_values.iter().enumerate() {
                if idx > 0 {
                    out.push(' ');
                }
                push_sq(out, &pv.name, "'\\''", false);
            }
            out.push_str("; return 0 ;;\n");
        }
    }
}

fn render_bash(root: &CmdNode, bins: &[String]) -> String {
    let ns = format!("__{}", sanitize_ident(&bins[0]));
    let mut nodes = Vec::new();
    root.flatten(&mut nodes);

    let mut out = String::new();
    let _ = writeln!(out, "# Bash completion for {}", bins.join(", "));
    let _ = writeln!(out);
    let _ = writeln!(out, "{ns}_match() {{");
    let _ = writeln!(out, "    local cur=\"$1\"");
    let _ = writeln!(out, "    shift");
    let _ = writeln!(out, "    COMPREPLY=()");
    let _ = writeln!(out, "    local cand");
    let _ = writeln!(out, "    for cand in \"$@\"; do");
    let _ = writeln!(out, "        case \"$cand\" in");
    let _ = writeln!(out, "            \"$cur\"*) COMPREPLY+=(\"$cand\") ;;");
    let _ = writeln!(out, "        esac");
    let _ = writeln!(out, "    done");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    let _ = writeln!(out, "{ns}_match_eq() {{");
    let _ = writeln!(out, "    local prefix=\"$1\"");
    let _ = writeln!(out, "    local val_cur=\"$2\"");
    let _ = writeln!(out, "    shift 2");
    let _ = writeln!(out, "    COMPREPLY=()");
    let _ = writeln!(out, "    local cand");
    let _ = writeln!(out, "    for cand in \"$@\"; do");
    let _ = writeln!(out, "        case \"$cand\" in");
    let _ = writeln!(
        out,
        "            \"$val_cur\"*) COMPREPLY+=(\"${{prefix}}=${{cand}}\") ;;"
    );
    let _ = writeln!(out, "        esac");
    let _ = writeln!(out, "    done");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);

    let _ = writeln!(out, "{ns}_complete() {{");
    let _ = writeln!(out, "    local cur=\"${{COMP_WORDS[COMP_CWORD]}}\"");
    let _ = writeln!(out, "    local node=0");
    let _ = writeln!(out, "    local i=1");
    let _ = writeln!(out, "    local after_double_dash=0");
    let _ = writeln!(out, "    local active_flag=\"\"");
    let _ = writeln!(out);
    let _ = writeln!(out, "    while [ \"$i\" -lt \"$COMP_CWORD\" ]; do");
    let _ = writeln!(out, "        local word=\"${{COMP_WORDS[$i]}}\"");
    let _ = writeln!(out, "        if [ \"$word\" = \"--\" ]; then");
    let _ = writeln!(out, "            after_double_dash=1");
    let _ = writeln!(out, "            break");
    let _ = writeln!(out, "        fi");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "        if [ \"$i\" -gt 1 ] && [ \"$word\" = \"=\" ]; then"
    );
    let _ = writeln!(
        out,
        "            local eq_prev=\"${{COMP_WORDS[$((i - 1))]}}\""
    );
    let _ = writeln!(out, "            case \"$eq_prev\" in");
    let _ = writeln!(out, "                --*)");
    let _ = writeln!(
        out,
        "                    if [ $((i + 1)) -lt \"$COMP_CWORD\" ]; then"
    );
    let _ = writeln!(out, "                        i=$((i + 2))");
    let _ = writeln!(out, "                        continue");
    let _ = writeln!(out, "                    else");
    let _ = writeln!(out, "                        active_flag=\"$eq_prev\"");
    let _ = writeln!(out, "                        break");
    let _ = writeln!(out, "                    fi");
    let _ = writeln!(out, "                    ;;");
    let _ = writeln!(out, "            esac");
    let _ = writeln!(out, "        fi");
    let _ = writeln!(out);
    let _ = writeln!(out, "        case \"$word\" in");
    let _ = writeln!(out, "            --*=*)");
    let _ = writeln!(out, "                i=$((i + 1))");
    let _ = writeln!(out, "                continue");
    let _ = writeln!(out, "                ;;");
    let _ = writeln!(out, "        esac");
    let _ = writeln!(out);
    let _ = writeln!(out, "        local takes_val=0");
    let _ = writeln!(out, "        case \"$node:$word\" in");
    for node in &nodes {
        let val_flags: Vec<String> = node
            .options
            .iter()
            .filter(|o| o.requires_value)
            .flat_map(|o| o.all_flags())
            .collect();
        if !val_flags.is_empty() {
            let mut pats = Vec::with_capacity(val_flags.len());
            for f in &val_flags {
                pats.push(format!("{}:{}", node.id, posix_sq(f)));
            }
            let _ = writeln!(out, "            {}) takes_val=1 ;;", pats.join("|"));
        }
    }
    let _ = writeln!(out, "        esac");
    let _ = writeln!(out, "        if [ \"$takes_val\" -eq 1 ]; then");
    let _ = writeln!(
        out,
        "            if [ $((i + 1)) -lt \"$COMP_CWORD\" ]; then"
    );
    let _ = writeln!(
        out,
        "                if [ \"${{COMP_WORDS[$((i + 1))]}}\" = \"=\" ]; then"
    );
    let _ = writeln!(
        out,
        "                    if [ $((i + 2)) -lt \"$COMP_CWORD\" ]; then"
    );
    let _ = writeln!(out, "                        i=$((i + 3))");
    let _ = writeln!(out, "                        continue");
    let _ = writeln!(out, "                    else");
    let _ = writeln!(out, "                        active_flag=\"$word\"");
    let _ = writeln!(out, "                        break");
    let _ = writeln!(out, "                    fi");
    let _ = writeln!(out, "                fi");
    let _ = writeln!(out, "                i=$((i + 2))");
    let _ = writeln!(out, "                continue");
    let _ = writeln!(out, "            else");
    let _ = writeln!(out, "                active_flag=\"$word\"");
    let _ = writeln!(out, "                break");
    let _ = writeln!(out, "            fi");
    let _ = writeln!(out, "        fi");
    let _ = writeln!(out);
    let _ = writeln!(out, "        case \"$word\" in");
    let _ = writeln!(out, "            -*)");
    let _ = writeln!(out, "                i=$((i + 1))");
    let _ = writeln!(out, "                continue");
    let _ = writeln!(out, "                ;;");
    let _ = writeln!(out, "        esac");
    let _ = writeln!(out);
    let _ = writeln!(out, "        case \"$node:$word\" in");
    for node in &nodes {
        for sub in &node.subcommands {
            let names = sub.all_names();
            let pats: Vec<String> = names
                .iter()
                .map(|n| format!("{}:{}", node.id, posix_sq(n)))
                .collect();
            let _ = writeln!(out, "            {}) node={} ;;", pats.join("|"), sub.id);
        }
    }
    let _ = writeln!(out, "        esac");
    let _ = writeln!(out, "        i=$((i + 1))");
    let _ = writeln!(out, "    done");
    let _ = writeln!(out);
    let _ = writeln!(out, "    COMPREPLY=()");
    let _ = writeln!(out, "    if [ \"$after_double_dash\" -eq 1 ]; then");
    let _ = writeln!(out, "        compopt -o default 2>/dev/null || true");
    let _ = writeln!(out, "        return 0");
    let _ = writeln!(out, "    fi");
    let _ = writeln!(out);
    let _ = writeln!(out, "    if [ -n \"$active_flag\" ]; then");
    let _ = writeln!(out, "        case \"$node:$active_flag\" in");
    emit_bash_pv_cases(&mut out, &nodes, &ns, "            ", false);
    let _ = writeln!(out, "        esac");
    let _ = writeln!(out, "        if [ \"${{#COMPREPLY[@]}}\" -eq 0 ]; then");
    let _ = writeln!(out, "            compopt -o default 2>/dev/null || true");
    let _ = writeln!(out, "        fi");
    let _ = writeln!(out, "        return 0");
    let _ = writeln!(out, "    fi");
    let _ = writeln!(out);
    let _ = writeln!(out, "    case \"$cur\" in");
    let _ = writeln!(out, "        --*=*)");
    let _ = writeln!(out, "            local eq_flag=\"${{cur%%=*}}\"");
    let _ = writeln!(out, "            local eq_val=\"${{cur#*=}}\"");
    let _ = writeln!(out, "            case \"$node:$eq_flag\" in");
    emit_bash_pv_cases(&mut out, &nodes, &ns, "                ", true);
    let _ = writeln!(out, "            esac");
    let _ = writeln!(out, "            if [ \"${{#COMPREPLY[@]}}\" -eq 0 ]; then");
    let _ = writeln!(
        out,
        "                compopt -o default 2>/dev/null || true"
    );
    let _ = writeln!(out, "            fi");
    let _ = writeln!(out, "            return 0");
    let _ = writeln!(out, "            ;;");
    let _ = writeln!(out, "        -*)");
    let _ = writeln!(out, "            case \"$node\" in");
    for node in &nodes {
        let flags = node_flag_words(node);
        if !flags.is_empty() {
            let mut line = format!("                {}) {ns}_match \"$cur\" ", node.id);
            push_quoted_list(&mut line, &flags);
            line.push_str(" ;;");
            let _ = writeln!(out, "{line}");
        }
    }
    let _ = writeln!(out, "            esac");
    let _ = writeln!(out, "            ;;");
    let _ = writeln!(out, "        *)");
    let _ = writeln!(out, "            case \"$node\" in");
    for node in &nodes {
        let mut all = node_sub_and_pos_words(node);
        all.extend(node_flag_words(node));
        if !all.is_empty() {
            let mut line = format!("                {}) {ns}_match \"$cur\" ", node.id);
            push_quoted_list(&mut line, &all);
            line.push_str(" ;;");
            let _ = writeln!(out, "{line}");
        }
    }
    let _ = writeln!(out, "            esac");
    let _ = writeln!(out, "            ;;");
    let _ = writeln!(out, "    esac");
    let _ = writeln!(out);
    let _ = writeln!(out, "    if [ \"${{#COMPREPLY[@]}}\" -eq 0 ]; then");
    let _ = writeln!(out, "        compopt -o default 2>/dev/null || true");
    let _ = writeln!(out, "    fi");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);

    for bin in bins {
        let _ = writeln!(out, "complete -F {ns}_complete {}", posix_sq(bin));
    }

    out
}

// ---------------------------------------------------------------------------
// Zsh generator
// ---------------------------------------------------------------------------

fn zsh_escape_bracket_desc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '[' => out.push_str("\\["),
            ']' => out.push_str("\\]"),
            c => out.push(c),
        }
    }
    out
}

fn zsh_escape_describe_item(name: &str, desc: &str) -> String {
    let mut out = String::with_capacity(name.len() + desc.len() + 2);
    for ch in name.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ':' => out.push_str("\\:"),
            c => out.push(c),
        }
    }
    if !desc.is_empty() {
        out.push(':');
        out.push_str(desc);
    }
    out
}

fn is_zsh_simple_word(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+' | '/' | '@'))
}

fn zsh_hint_action(hint: clap::ValueHint, value_name: &str) -> &'static str {
    match hint {
        clap::ValueHint::DirPath => "_files -/",
        clap::ValueHint::CommandName => "_command_names -e",
        clap::ValueHint::CommandWithArguments => "_normal",
        clap::ValueHint::Username => "_users",
        clap::ValueHint::Hostname => "_hosts",
        clap::ValueHint::Other => " ",
        clap::ValueHint::Unknown
            if value_name.eq_ignore_ascii_case("DIR")
                || value_name.eq_ignore_ascii_case("DIRECTORY") =>
        {
            "_files -/"
        }
        _ => "_files",
    }
}

fn zsh_arg_action(
    pvs: &[PossibleVal],
    hint: clap::ValueHint,
    value_name: &str,
    state_counter: &mut usize,
    pv_states: &mut Vec<(String, String, Vec<PossibleVal>)>,
) -> String {
    if pvs.is_empty() {
        return zsh_hint_action(hint, value_name).to_string();
    }
    let all_simple_no_help = pvs
        .iter()
        .all(|pv| pv.help.is_empty() && is_zsh_simple_word(&pv.name));
    if all_simple_no_help {
        let joined: Vec<&str> = pvs.iter().map(|pv| pv.name.as_str()).collect();
        return format!("({})", joined.join(" "));
    }
    let state_name = format!("pv_{}", *state_counter);
    *state_counter += 1;
    pv_states.push((state_name.clone(), value_name.to_string(), pvs.to_vec()));
    format!("->{state_name}")
}

fn render_zsh_node(out: &mut String, node: &CmdNode, ns: &str) {
    let fn_name = if node.id == 0 {
        ns.to_string()
    } else {
        format!("{ns}_cmd_{}", node.id)
    };

    let mut state_counter = 0usize;
    let mut pv_states: Vec<(String, String, Vec<PossibleVal>)> = Vec::new();
    let mut specs: Vec<String> = Vec::new();

    for opt in &node.options {
        let all_names = opt.all_flags();
        let excl = if !opt.repeatable && all_names.len() > 1 {
            format!("({})", all_names.join(" "))
        } else {
            String::new()
        };
        let mult = if opt.repeatable { "*" } else { "" };
        let desc = if opt.help.is_empty() {
            String::new()
        } else {
            format!("[{}]", zsh_escape_bracket_desc(&opt.help))
        };
        let val_suffix = if opt.takes_values {
            let action = zsh_arg_action(
                &opt.possible_values,
                opt.value_hint,
                &opt.value_name,
                &mut state_counter,
                &mut pv_states,
            );
            let colon = if opt.requires_value { ":" } else { "::" };
            let vname = opt.value_name.replace(':', "\\:");
            format!("{colon}{vname}:{action}")
        } else {
            String::new()
        };

        for long in &opt.longs {
            let eq = if opt.takes_values { "=" } else { "" };
            specs.push(format!("{excl}{mult}--{long}{eq}{desc}{val_suffix}"));
        }
        for short in &opt.shorts {
            specs.push(format!("{excl}{mult}-{short}{desc}{val_suffix}"));
        }
    }

    let has_subs = !node.subcommands.is_empty();
    let mut first_pos_pvs: Vec<PossibleVal> = Vec::new();
    if has_subs {
        if let Some(first_pos) = node.positionals.first() {
            first_pos_pvs = first_pos.possible_values.clone();
        }
        specs.push("1: :->cmds".to_string());
        specs.push("*::arg:->args".to_string());
    } else {
        for (idx, pos) in node.positionals.iter().enumerate() {
            let action = zsh_arg_action(
                &pos.possible_values,
                pos.value_hint,
                &pos.name,
                &mut state_counter,
                &mut pv_states,
            );
            let pname = pos.name.replace(':', "\\:");
            if pos.multiple {
                specs.push(format!("*:{pname}:{action}"));
            } else {
                specs.push(format!("{}:{pname}:{action}", idx + 1));
            }
        }
    }

    let needs_state = has_subs || !pv_states.is_empty();
    let _ = writeln!(out, "{fn_name}() {{");
    if needs_state {
        let _ = writeln!(out, "    local context state state_descr line");
        let _ = writeln!(out, "    typeset -A opt_args");
        let _ = writeln!(out, "    local ret=1");
        let _ = writeln!(out, "    _arguments -C -s -S \\");
    } else {
        let _ = writeln!(out, "    local ret=1");
        let _ = writeln!(out, "    _arguments -s -S \\");
    }

    if specs.is_empty() {
        let _ = writeln!(out, "        && ret=0");
    } else {
        for spec in &specs {
            let _ = writeln!(out, "        {} \\", posix_sq(spec));
        }
        let _ = writeln!(out, "        && ret=0");
    }

    if needs_state {
        let _ = writeln!(out);
        let _ = writeln!(out, "    case \"$state\" in");
        if has_subs {
            let _ = writeln!(out, "        cmds)");
            let _ = writeln!(out, "            local -a _cmds");
            let _ = writeln!(out, "            _cmds=(");
            for sub in &node.subcommands {
                for alias_or_name in sub.all_names() {
                    let item = zsh_escape_describe_item(&alias_or_name, &sub.about);
                    let _ = writeln!(out, "                {}", posix_sq(&item));
                }
            }
            let _ = writeln!(out, "            )");
            let _ = writeln!(
                out,
                "            _describe -t commands 'subcommands' _cmds && ret=0"
            );
            if !first_pos_pvs.is_empty() {
                let _ = writeln!(out, "            local -a _pos_vals");
                let _ = writeln!(out, "            _pos_vals=(");
                for pv in &first_pos_pvs {
                    let item = zsh_escape_describe_item(&pv.name, &pv.help);
                    let _ = writeln!(out, "                {}", posix_sq(&item));
                }
                let _ = writeln!(out, "            )");
                let _ = writeln!(
                    out,
                    "            _describe -t values 'values' _pos_vals && ret=0"
                );
            }
            let _ = writeln!(out, "            ;;");

            let _ = writeln!(out, "        args)");
            let _ = writeln!(out, "            case \"$line[1]\" in");
            for sub in &node.subcommands {
                let pats: Vec<String> = sub.all_names().iter().map(|n| posix_sq(n)).collect();
                let _ = writeln!(
                    out,
                    "                {}) {ns}_cmd_{} && ret=0 ;;",
                    pats.join("|"),
                    sub.id
                );
            }
            let _ = writeln!(out, "            esac");
            let _ = writeln!(out, "            ;;");
        }

        for (state_name, val_name, pvs) in &pv_states {
            let _ = writeln!(out, "        {state_name})");
            let _ = writeln!(out, "            local -a _{state_name}");
            let _ = writeln!(out, "            _{state_name}=(");
            for pv in pvs {
                let item = zsh_escape_describe_item(&pv.name, &pv.help);
                let _ = writeln!(out, "                {}", posix_sq(&item));
            }
            let _ = writeln!(out, "            )");
            let _ = writeln!(
                out,
                "            _describe -t values {} _{state_name} && ret=0",
                posix_sq(val_name)
            );
            let _ = writeln!(out, "            ;;");
        }
        let _ = writeln!(out, "    esac");
    }
    let _ = writeln!(out, "    return ret");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
}

fn render_zsh(root: &CmdNode, bins: &[String]) -> String {
    let ns = format!("_{}", sanitize_ident(&bins[0]));
    let mut nodes = Vec::new();
    root.flatten(&mut nodes);

    let mut out = String::new();
    let _ = writeln!(out, "#compdef {}", bins.join(" "));
    let _ = writeln!(out);

    for node in nodes.iter().rev() {
        render_zsh_node(&mut out, node, &ns);
    }

    let compdef_bins: Vec<String> = bins.iter().map(|b| posix_sq(b)).collect();
    let _ = writeln!(
        out,
        "if (( ${{+compstate}} )) || [[ \"${{funcstack[1]:-}}\" == {} ]]; then",
        posix_sq(&ns)
    );
    let _ = writeln!(out, "    {ns} \"$@\"");
    let _ = writeln!(out, "elif (( ${{+functions[compdef]}} )); then");
    let _ = writeln!(out, "    compdef {ns} {}", compdef_bins.join(" "));
    let _ = writeln!(out, "fi");

    out
}

// ---------------------------------------------------------------------------
// Fish generator
// ---------------------------------------------------------------------------

fn fish_sq(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    push_sq(&mut out, raw, "\\'", true);
    out
}

fn collect_paths<'a>(
    node: &'a CmdNode,
    stack: &mut Vec<&'a CmdNode>,
    out: &mut Vec<Vec<&'a CmdNode>>,
) {
    stack.push(node);
    out.push(stack.clone());
    for sub in &node.subcommands {
        collect_paths(sub, stack, out);
    }
    stack.pop();
}

fn fish_condition_for_path(path: &[&CmdNode], all_paths: &[Vec<&CmdNode>]) -> String {
    let current = path[path.len() - 1];
    if path.len() == 1 {
        let child_names: Vec<String> = current
            .subcommands
            .iter()
            .flat_map(|s| s.all_names())
            .collect();
        if child_names.is_empty() {
            return "true".to_string();
        }
        return format!("not __fish_seen_subcommand_from {}", child_names.join(" "));
    }

    let mut path_names = BTreeSet::new();
    let mut clauses = Vec::new();
    for seg in &path[1..] {
        let seg_names = seg.all_names();
        for n in &seg_names {
            path_names.insert(n.clone());
        }
        clauses.push(format!(
            "__fish_seen_subcommand_from {}",
            seg_names.join(" ")
        ));
    }

    let child_names: Vec<String> = current
        .subcommands
        .iter()
        .flat_map(|s| s.all_names())
        .filter(|n| !path_names.contains(n))
        .collect();
    if !child_names.is_empty() {
        clauses.push(format!(
            "not __fish_seen_subcommand_from {}",
            child_names.join(" ")
        ));
    }

    let current_names: BTreeSet<String> = current.all_names().into_iter().collect();
    let path_ids: BTreeSet<usize> = path.iter().map(|n| n.id).collect();
    let mut exclude_tokens = BTreeSet::new();
    for other_path in all_paths {
        let other_leaf = other_path[other_path.len() - 1];
        if path_ids.contains(&other_leaf.id) {
            continue;
        }
        if other_leaf
            .all_names()
            .iter()
            .any(|n| current_names.contains(n))
        {
            for anc in &other_path[1..] {
                if !path_ids.contains(&anc.id)
                    && !anc.all_names().iter().any(|n| current_names.contains(n))
                {
                    for name in anc.all_names() {
                        if !path_names.contains(&name) {
                            exclude_tokens.insert(name);
                        }
                    }
                    break;
                }
            }
        }
    }
    if !exclude_tokens.is_empty() {
        let joined: Vec<String> = exclude_tokens.into_iter().collect();
        clauses.push(format!(
            "not __fish_seen_subcommand_from {}",
            joined.join(" ")
        ));
    }

    clauses.join("; and ")
}

fn emit_fish_opt_line(
    out: &mut String,
    bin: &str,
    cond: Option<&str>,
    short: Option<char>,
    long: Option<&str>,
    opt: &OptSpec,
) {
    let mut line = format!("complete -c {}", fish_sq(bin));
    if let Some(c) = cond {
        let _ = write!(line, " -n {}", fish_sq(c));
    }
    if let Some(s) = short {
        let _ = write!(line, " -s {s}");
    }
    if let Some(l) = long {
        if l.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            let _ = write!(line, " -l {l}");
        } else {
            let _ = write!(line, " -l {}", fish_sq(l));
        }
    }
    if !opt.help.is_empty() {
        let _ = write!(line, " -d {}", fish_sq(&opt.help));
    }
    if opt.takes_values {
        if !opt.possible_values.is_empty() {
            let vals: Vec<String> = opt
                .possible_values
                .iter()
                .map(|pv| pv.name.clone())
                .collect();
            let _ = write!(line, " -xa {}", fish_sq(&vals.join(" ")));
        } else if opt.value_hint == clap::ValueHint::Other {
            line.push_str(" -x");
        } else {
            line.push_str(" -r");
        }
    }
    let _ = writeln!(out, "{line}");
}

fn render_fish(root: &CmdNode, bins: &[String]) -> String {
    let mut paths = Vec::new();
    let mut stack = Vec::new();
    collect_paths(root, &mut stack, &mut paths);

    let mut out = String::new();
    let _ = writeln!(out, "# Fish completion for {}", bins.join(", "));
    let _ = writeln!(out);

    for bin in bins {
        for path in &paths {
            let node = path[path.len() - 1];
            let cond_str = fish_condition_for_path(path, &paths);
            let cond_opt = if cond_str == "true" {
                None
            } else {
                Some(cond_str.as_str())
            };

            for opt in &node.options {
                let first_short = opt.shorts.first().copied();
                let first_long = opt.longs.first().map(String::as_str);
                emit_fish_opt_line(&mut out, bin, cond_opt, first_short, first_long, opt);

                if opt.shorts.len() > 1 {
                    for &extra_short in &opt.shorts[1..] {
                        emit_fish_opt_line(&mut out, bin, cond_opt, Some(extra_short), None, opt);
                    }
                }
                if opt.longs.len() > 1 {
                    for extra_long in &opt.longs[1..] {
                        emit_fish_opt_line(
                            &mut out,
                            bin,
                            cond_opt,
                            None,
                            Some(extra_long.as_str()),
                            opt,
                        );
                    }
                }
            }

            for sub in &node.subcommands {
                for name in sub.all_names() {
                    let mut line = format!("complete -c {}", fish_sq(bin));
                    if let Some(c) = cond_opt {
                        let _ = write!(line, " -n {}", fish_sq(c));
                    }
                    let _ = write!(line, " -f -a {}", fish_sq(&name));
                    if !sub.about.is_empty() {
                        let _ = write!(line, " -d {}", fish_sq(&sub.about));
                    }
                    let _ = writeln!(out, "{line}");
                }
            }

            for pos in &node.positionals {
                if !pos.possible_values.is_empty() {
                    let vals: Vec<String> = pos
                        .possible_values
                        .iter()
                        .map(|pv| pv.name.clone())
                        .collect();
                    let mut line = format!("complete -c {}", fish_sq(bin));
                    if let Some(c) = cond_opt {
                        let _ = write!(line, " -n {}", fish_sq(c));
                    }
                    let _ = write!(line, " -f -a {}", fish_sq(&vals.join(" ")));
                    let _ = writeln!(out, "{line}");
                }
            }
        }
    }

    out
}

// ---------------------------------------------------------------------------
// PowerShell generator
// ---------------------------------------------------------------------------

fn pwsh_sq(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    push_sq(&mut out, raw, "''", false);
    out
}

fn pwsh_tooltip(text: &str, fallback: &str) -> String {
    if text.is_empty() {
        fallback.to_string()
    } else {
        text.to_string()
    }
}

fn emit_pwsh_result(
    out: &mut String,
    indent: &str,
    completion_expr: &str,
    list_item: &str,
    kind: &str,
    tip: &str,
) {
    let _ = writeln!(
        out,
        "{indent}$completions += [System.Management.Automation.CompletionResult]::new({completion_expr}, {}, '{kind}', {})",
        pwsh_sq(list_item),
        pwsh_sq(tip)
    );
}

fn render_powershell(root: &CmdNode, bins: &[String]) -> String {
    let mut nodes = Vec::new();
    root.flatten(&mut nodes);

    let mut out = String::new();
    let _ = writeln!(out, "# PowerShell completion for {}", bins.join(", "));
    let _ = writeln!(out);
    let _ = writeln!(out, "$scriptBlock = {{");
    let _ = writeln!(
        out,
        "    param($wordToComplete, $commandAst, $cursorPosition)"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "    $elements = $commandAst.CommandElements");
    let _ = writeln!(out, "    $tokens = @()");
    let _ = writeln!(out, "    for ($i = 1; $i -lt $elements.Count; $i++) {{");
    let _ = writeln!(out, "        $el = $elements[$i]");
    let _ = writeln!(
        out,
        "        if ($el.Extent.EndOffset -lt $cursorPosition) {{"
    );
    let _ = writeln!(
        out,
        "            if ($el -is [System.Management.Automation.Language.StringConstantExpressionAst]) {{"
    );
    let _ = writeln!(out, "                $tokens += $el.Value");
    let _ = writeln!(out, "            }} else {{");
    let _ = writeln!(out, "                $tokens += $el.Extent.Text");
    let _ = writeln!(out, "            }}");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    $node = 0");
    let _ = writeln!(out, "    $afterDoubleDash = $false");
    let _ = writeln!(out, "    $activeFlag = $null");
    let _ = writeln!(out);
    let _ = writeln!(out, "    for ($i = 0; $i -lt $tokens.Count; $i++) {{");
    let _ = writeln!(out, "        $tok = $tokens[$i]");
    let _ = writeln!(out, "        if ($tok -eq '--') {{");
    let _ = writeln!(out, "            $afterDoubleDash = $true");
    let _ = writeln!(out, "            break");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        if ($tok -like '--*=*') {{");
    let _ = writeln!(out, "            continue");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "        $takesVal = $false");
    let _ = writeln!(
        out,
        "        switch -CaseSensitive -Exact (\"$($node):$tok\") {{"
    );
    for node in &nodes {
        for opt in &node.options {
            if !opt.requires_value {
                continue;
            }
            for f in opt.all_flags() {
                let key = format!("{}:{f}", node.id);
                let _ = writeln!(
                    out,
                    "            {} {{ $takesVal = $true; break }}",
                    pwsh_sq(&key)
                );
            }
        }
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        if ($takesVal) {{");
    let _ = writeln!(out, "            if (($i + 1) -lt $tokens.Count) {{");
    let _ = writeln!(out, "                $i++");
    let _ = writeln!(out, "                continue");
    let _ = writeln!(out, "            }} else {{");
    let _ = writeln!(out, "                $activeFlag = $tok");
    let _ = writeln!(out, "                break");
    let _ = writeln!(out, "            }}");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        if ($tok.StartsWith('-')) {{");
    let _ = writeln!(out, "            continue");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "        switch -CaseSensitive -Exact (\"$($node):$tok\") {{"
    );
    for node in &nodes {
        for sub in &node.subcommands {
            for name in sub.all_names() {
                let key = format!("{}:{name}", node.id);
                let _ = writeln!(
                    out,
                    "            {} {{ $node = {}; break }}",
                    pwsh_sq(&key),
                    sub.id
                );
            }
        }
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    if ($afterDoubleDash) {{");
    let _ = writeln!(out, "        return");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    $completions = @()");
    let _ = writeln!(out);
    let _ = writeln!(out, "    if ($null -ne $activeFlag) {{");
    let _ = writeln!(
        out,
        "        switch -CaseSensitive -Exact (\"$($node):$activeFlag\") {{"
    );
    for node in &nodes {
        for opt in &node.options {
            if !opt.takes_values || opt.possible_values.is_empty() {
                continue;
            }
            for f in opt.all_flags() {
                let key = format!("{}:{f}", node.id);
                let _ = writeln!(out, "            {} {{", pwsh_sq(&key));
                for pv in &opt.possible_values {
                    let tip = pwsh_tooltip(&pv.help, &pv.name);
                    let quoted = pwsh_sq(&pv.name);
                    emit_pwsh_result(
                        &mut out,
                        "                ",
                        &quoted,
                        &pv.name,
                        "ParameterValue",
                        &tip,
                    );
                }
                let _ = writeln!(out, "                break");
                let _ = writeln!(out, "            }}");
            }
        }
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(
        out,
        "        $completions | Where-Object {{ $_.CompletionText.StartsWith($wordToComplete, [System.StringComparison]::Ordinal) }}"
    );
    let _ = writeln!(out, "        return");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    if ($wordToComplete -like '--*=*') {{");
    let _ = writeln!(out, "        $eqIdx = $wordToComplete.IndexOf('=')");
    let _ = writeln!(
        out,
        "        $eqFlag = $wordToComplete.Substring(0, $eqIdx)"
    );
    let _ = writeln!(
        out,
        "        $eqVal = $wordToComplete.Substring($eqIdx + 1)"
    );
    let _ = writeln!(
        out,
        "        switch -CaseSensitive -Exact (\"$($node):$eqFlag\") {{"
    );
    for node in &nodes {
        for opt in &node.options {
            if !opt.takes_values || opt.possible_values.is_empty() {
                continue;
            }
            for long_flag in opt.all_long_flags() {
                let key = format!("{}:{long_flag}", node.id);
                let _ = writeln!(out, "            {} {{", pwsh_sq(&key));
                for pv in &opt.possible_values {
                    let tip = pwsh_tooltip(&pv.help, &pv.name);
                    let quoted = pwsh_sq(&pv.name);
                    let _ = writeln!(
                        out,
                        "                if ({quoted}.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {{"
                    );
                    emit_pwsh_result(
                        &mut out,
                        "                    ",
                        &format!("\"$eqFlag=\" + {quoted}"),
                        &pv.name,
                        "ParameterValue",
                        &tip,
                    );
                    let _ = writeln!(out, "                }}");
                }
                let _ = writeln!(out, "                break");
                let _ = writeln!(out, "            }}");
            }
        }
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        $completions");
    let _ = writeln!(out, "        return");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    switch -Exact ($node) {{");
    for node in &nodes {
        let _ = writeln!(out, "        {} {{", node.id);
        for sub in &node.subcommands {
            for name in sub.all_names() {
                let tip = pwsh_tooltip(&sub.about, &name);
                let quoted = pwsh_sq(&name);
                emit_pwsh_result(&mut out, "            ", &quoted, &name, "Command", &tip);
            }
        }
        for pos in &node.positionals {
            for pv in &pos.possible_values {
                let tip = pwsh_tooltip(&pv.help, &pv.name);
                let quoted = pwsh_sq(&pv.name);
                emit_pwsh_result(
                    &mut out,
                    "            ",
                    &quoted,
                    &pv.name,
                    "ParameterValue",
                    &tip,
                );
            }
        }
        for opt in &node.options {
            for flag in opt.all_flags() {
                let tip = pwsh_tooltip(&opt.help, &flag);
                let quoted = pwsh_sq(&flag);
                emit_pwsh_result(
                    &mut out,
                    "            ",
                    &quoted,
                    &flag,
                    "ParameterName",
                    &tip,
                );
            }
        }
        let _ = writeln!(out, "            break");
        let _ = writeln!(out, "        }}");
    }
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "    $completions | Where-Object {{ $_.CompletionText.StartsWith($wordToComplete, [System.StringComparison]::Ordinal) }}"
    );
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);

    let bin_list: Vec<String> = bins.iter().map(|b| pwsh_sq(b)).collect();
    let _ = writeln!(
        out,
        "Register-ArgumentCompleter -Native -CommandName @({}) -ScriptBlock $scriptBlock",
        bin_list.join(", ")
    );

    out
}

// ---------------------------------------------------------------------------
// Elvish generator
// ---------------------------------------------------------------------------

fn elvish_sq(raw: &str) -> String {
    pwsh_sq(raw)
}

fn elvish_key(raw: &str) -> String {
    let bare = !raw.is_empty()
        && raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if bare {
        raw.to_string()
    } else {
        elvish_sq(raw)
    }
}

fn emit_elvish_candidate(out: &mut String, indent: &str, name: &str, desc: &str) {
    if desc.is_empty() {
        let _ = writeln!(out, "{indent}edit:complex-candidate {}", elvish_sq(name));
    } else {
        let display = format!("{name} ({desc})");
        let _ = writeln!(
            out,
            "{indent}edit:complex-candidate {} &display={}",
            elvish_sq(name),
            elvish_sq(&display)
        );
    }
}

fn render_elvish(root: &CmdNode, bins: &[String]) -> String {
    let ns = format!("_{}", sanitize_ident(&bins[0]));
    let mut nodes = Vec::new();
    root.flatten(&mut nodes);

    let mut out = String::new();
    let _ = writeln!(out, "# Elvish completion for {}", bins.join(", "));
    let _ = writeln!(out, "use str");
    let _ = writeln!(out);

    let _ = writeln!(out, "var {ns}_val_flags = [");
    for node in &nodes {
        for opt in &node.options {
            if !opt.takes_values {
                continue;
            }
            for f in opt.all_flags() {
                let key = format!("{}:{f}", node.id);
                let _ = writeln!(
                    out,
                    "    &{}={}",
                    elvish_sq(&key),
                    if opt.requires_value {
                        "$true"
                    } else {
                        "$false"
                    }
                );
            }
        }
    }
    let _ = writeln!(out, "]");
    let _ = writeln!(out);

    let _ = writeln!(out, "var {ns}_sub_next = [");
    for node in &nodes {
        for sub in &node.subcommands {
            for name in sub.all_names() {
                let key = format!("{}:{name}", node.id);
                let _ = writeln!(
                    out,
                    "    &{}={}",
                    elvish_sq(&key),
                    elvish_sq(&sub.id.to_string())
                );
            }
        }
    }
    let _ = writeln!(out, "]");
    let _ = writeln!(out);

    for node in &nodes {
        let _ = writeln!(
            out,
            "fn {ns}_node_{} {{|cur prev_flag eq_flag eq_val|",
            node.id
        );
        let _ = writeln!(out, "    if (not (eq $prev_flag '')) {{");
        let has_flag_pvs = node.options.iter().any(|o| {
            o.takes_values
                && (!o.possible_values.is_empty() || o.value_hint == clap::ValueHint::Other)
        });
        if has_flag_pvs {
            let mut first = true;
            for opt in &node.options {
                if !opt.takes_values
                    || (opt.possible_values.is_empty() && opt.value_hint != clap::ValueHint::Other)
                {
                    continue;
                }
                let cond_parts: Vec<String> = opt
                    .all_flags()
                    .iter()
                    .map(|f| format!("(eq $prev_flag {})", elvish_sq(f)))
                    .collect();
                let cond = cond_parts.join(" ");
                let kw = if first { "if" } else { "elif" };
                first = false;
                let expr = if cond_parts.len() > 1 {
                    format!("(or {cond})")
                } else {
                    cond
                };
                let _ = writeln!(out, "        {kw} {expr} {{");
                for pv in &opt.possible_values {
                    let _ = writeln!(
                        out,
                        "            if (str:has-prefix {} $cur) {{",
                        elvish_sq(&pv.name)
                    );
                    emit_elvish_candidate(&mut out, "                ", &pv.name, &pv.help);
                    let _ = writeln!(out, "            }}");
                }
                let _ = writeln!(out, "            return");
                let _ = writeln!(out, "        }}");
            }
        }
        let _ = writeln!(out, "        edit:complete-filename $cur");
        let _ = writeln!(out, "        return");
        let _ = writeln!(out, "    }}");

        let _ = writeln!(out, "    if (not (eq $eq_flag '')) {{");
        let has_long_pvs = node.options.iter().any(|o| {
            o.takes_values
                && !o.longs.is_empty()
                && (!o.possible_values.is_empty() || o.value_hint == clap::ValueHint::Other)
        });
        if has_long_pvs {
            let mut first = true;
            for opt in &node.options {
                if !opt.takes_values
                    || opt.longs.is_empty()
                    || (opt.possible_values.is_empty() && opt.value_hint != clap::ValueHint::Other)
                {
                    continue;
                }
                let cond_parts: Vec<String> = opt
                    .all_long_flags()
                    .iter()
                    .map(|f| format!("(eq $eq_flag {})", elvish_sq(f)))
                    .collect();
                let kw = if first { "if" } else { "elif" };
                first = false;
                let expr = if cond_parts.len() > 1 {
                    format!("(or {})", cond_parts.join(" "))
                } else {
                    cond_parts[0].clone()
                };
                let _ = writeln!(out, "        {kw} {expr} {{");
                for pv in &opt.possible_values {
                    let _ = writeln!(
                        out,
                        "            if (str:has-prefix {} $eq_val) {{",
                        elvish_sq(&pv.name)
                    );
                    let _ = writeln!(
                        out,
                        "                var full = $eq_flag'='{}\n                edit:complex-candidate $full &display={}",
                        elvish_sq(&pv.name),
                        elvish_sq(&if pv.help.is_empty() {
                            pv.name.clone()
                        } else {
                            format!("{} ({})", pv.name, pv.help)
                        })
                    );
                    let _ = writeln!(out, "            }}");
                }
                let _ = writeln!(out, "            return");
                let _ = writeln!(out, "        }}");
            }
        }
        let _ = writeln!(out, "        return");
        let _ = writeln!(out, "    }}");

        let _ = writeln!(out, "    var matched = 0");
        let _ = writeln!(out, "    if (not (str:has-prefix $cur '-')) {{");
        for sub in &node.subcommands {
            for name in sub.all_names() {
                let _ = writeln!(
                    out,
                    "        if (str:has-prefix {} $cur) {{",
                    elvish_sq(&name)
                );
                emit_elvish_candidate(&mut out, "            ", &name, &sub.about);
                let _ = writeln!(out, "            set matched = (+ $matched 1)");
                let _ = writeln!(out, "        }}");
            }
        }
        for pos in &node.positionals {
            for pv in &pos.possible_values {
                let _ = writeln!(
                    out,
                    "        if (str:has-prefix {} $cur) {{",
                    elvish_sq(&pv.name)
                );
                emit_elvish_candidate(&mut out, "            ", &pv.name, &pv.help);
                let _ = writeln!(out, "            set matched = (+ $matched 1)");
                let _ = writeln!(out, "        }}");
            }
        }
        let _ = writeln!(out, "    }}");
        for opt in &node.options {
            for flag in opt.all_flags() {
                let _ = writeln!(out, "    if (str:has-prefix {} $cur) {{", elvish_sq(&flag));
                emit_elvish_candidate(&mut out, "        ", &flag, &opt.help);
                let _ = writeln!(out, "        set matched = (+ $matched 1)");
                let _ = writeln!(out, "    }}");
            }
        }
        let _ = writeln!(out, "    if (eq $matched 0) {{");
        let _ = writeln!(out, "        edit:complete-filename $cur");
        let _ = writeln!(out, "    }}");
        let _ = writeln!(out, "}}");
        let _ = writeln!(out);
    }

    let _ = writeln!(out, "var {ns}_dispatch = [");
    for node in &nodes {
        let _ = writeln!(
            out,
            "    &{}=${ns}_node_{}~",
            elvish_sq(&node.id.to_string()),
            node.id
        );
    }
    let _ = writeln!(out, "]");
    let _ = writeln!(out);

    let _ = writeln!(out, "var {ns}_completer = {{|@words|");
    let _ = writeln!(out, "    if (< (count $words) 2) {{");
    let _ = writeln!(out, "        return");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "    var cur = $words[-1]");
    let _ = writeln!(out, "    var limit = (- (count $words) 1)");
    let _ = writeln!(out, "    var node = '0'");
    let _ = writeln!(out, "    var after_dd = $false");
    let _ = writeln!(out, "    var prev_flag = ''");
    let _ = writeln!(out, "    var i = 1");
    let _ = writeln!(out);
    let _ = writeln!(out, "    while (< $i $limit) {{");
    let _ = writeln!(out, "        var w = $words[$i]");
    let _ = writeln!(out, "        if (eq $w '--') {{");
    let _ = writeln!(out, "            set after_dd = $true");
    let _ = writeln!(out, "            break");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(
        out,
        "        if (and (str:has-prefix $w '--') (str:contains $w '=')) {{"
    );
    let _ = writeln!(out, "            set i = (+ $i 1)");
    let _ = writeln!(out, "            continue");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        var fkey = $node':'$w");
    let _ = writeln!(
        out,
        "        if (and (has-key ${ns}_val_flags $fkey) ${ns}_val_flags[$fkey]) {{"
    );
    let _ = writeln!(out, "            if (< (+ $i 1) $limit) {{");
    let _ = writeln!(out, "                set i = (+ $i 2)");
    let _ = writeln!(out, "                continue");
    let _ = writeln!(out, "            }} else {{");
    let _ = writeln!(out, "                set prev_flag = $w");
    let _ = writeln!(out, "                break");
    let _ = writeln!(out, "            }}");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        if (str:has-prefix $w '-') {{");
    let _ = writeln!(out, "            set i = (+ $i 1)");
    let _ = writeln!(out, "            continue");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        var skey = $node':'$w");
    let _ = writeln!(out, "        if (has-key ${ns}_sub_next $skey) {{");
    let _ = writeln!(out, "            set node = ${ns}_sub_next[$skey]");
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "        set i = (+ $i 1)");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    if $after_dd {{");
    let _ = writeln!(out, "        edit:complete-filename $cur");
    let _ = writeln!(out, "        return");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "    var eq_flag = ''");
    let _ = writeln!(out, "    var eq_val = ''");
    let _ = writeln!(
        out,
        "    if (and (eq $prev_flag '') (str:has-prefix $cur '--') (str:contains $cur '=')) {{"
    );
    let _ = writeln!(out, "        var parts = [(str:split &max=2 '=' $cur)]");
    let _ = writeln!(out, "        set eq_flag = $parts[0]");
    let _ = writeln!(out, "        set eq_val = $parts[1]");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(
        out,
        "    ${ns}_dispatch[$node] $cur $prev_flag $eq_flag $eq_val"
    );
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);

    for bin in bins {
        let _ = writeln!(
            out,
            "set edit:completion:arg-completer[{}] = ${ns}_completer",
            elvish_key(bin)
        );
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{Arg, ArgAction, Command, builder::PossibleValue};
    use std::io::Write;
    use std::process::{Command as ProcCommand, Stdio};

    fn sample_cli() -> Command {
        Command::new("freedas")
            .about("Freedas CLI\nwith multi-line 'quotes' and \"double\" [brackets]")
            .arg(
                Arg::new("cd")
                    .long("cd")
                    .short('C')
                    .global(true)
                    .value_name("DIR")
                    .value_hint(clap::ValueHint::DirPath)
                    .help("Change working 'dir'\nand continue"),
            )
            .arg(
                Arg::new("continue")
                    .long("continue")
                    .short('c')
                    .action(ArgAction::SetTrue)
                    .help("Continue previous session"),
            )
            .arg(
                Arg::new("secret-flag")
                    .long("secret-flag")
                    .hide(true)
                    .action(ArgAction::SetTrue)
                    .help("Hidden flag"),
            )
            .subcommand(
                Command::new("run")
                    .about("Run a task")
                    .visible_alias("exec")
                    .alias("hidden-sub-alias")
                    .arg(
                        Arg::new("format")
                            .long("format")
                            .short('f')
                            .visible_alias("fmt")
                            .alias("hidden-flag-alias")
                            .value_parser([
                                PossibleValue::new("json").help("JSON [structured] output"),
                                PossibleValue::new("text").help("Plain 'text' output"),
                                PossibleValue::new("secret-fmt").hide(true),
                            ]),
                    )
                    .arg(
                        Arg::new("color")
                            .long("color")
                            .value_parser(["auto", "always", "never"]),
                    )
                    .arg(
                        Arg::new("verbose")
                            .short('v')
                            .long("verbose")
                            .visible_short_alias('V')
                            .action(ArgAction::Count)
                            .help("Increase verbosity"),
                    ),
            )
            .subcommand(
                Command::new("session")
                    .about("Session management")
                    .subcommand(
                        Command::new("list").about("List sessions").arg(
                            Arg::new("all")
                                .long("all")
                                .action(ArgAction::SetTrue)
                                .help("Include archived"),
                        ),
                    )
                    .subcommand(
                        Command::new("hidden-nested")
                            .hide(true)
                            .arg(Arg::new("ghost").long("ghost")),
                    ),
            )
            .subcommand(
                Command::new("secret-cmd")
                    .hide(true)
                    .about("Never shown")
                    .arg(Arg::new("secret-opt").long("secret-opt")),
            )
    }

    fn command_exists(name: &str) -> bool {
        ProcCommand::new("which")
            .arg(name)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn run_syntax_check(program: &str, args: &[&str], script: &str) {
        let mut child = ProcCommand::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("failed to spawn {program}: {e}"));
        {
            let stdin = child.stdin.as_mut().expect("stdin piped");
            stdin
                .write_all(script.as_bytes())
                .expect("write script to stdin");
        }
        let output = child.wait_with_output().expect("wait for syntax check");
        assert!(
            output.status.success(),
            "{program} {args:?} failed ({}):\nstdout:\n{}\nstderr:\n{}\nscript:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
            script
        );
    }

    #[test]
    fn rejects_unknown_shell() {
        let cli = sample_cli();
        let err = generate(&cli, "tcsh", &["freedas"]).unwrap_err();
        assert!(err.contains("unsupported shell"), "unexpected err: {err}");
    }

    #[test]
    fn shell_names_are_case_insensitive_and_cover_common_tree_invariants() {
        let cli = sample_cli();
        let shells = ["BASH", "Zsh", "FiSh", "PowerShell", "PWSH", "ElViSh"];
        for sh in shells {
            let script = generate(&cli, sh, &["freedas", "fd"])
                .unwrap_or_else(|e| panic!("generate failed for {sh}: {e}"));
            assert!(script.contains("freedas"), "{sh} missing freedas bin");
            assert!(script.contains("fd"), "{sh} missing fd bin");
            assert!(script.contains("run"), "{sh} missing run subcommand");
            assert!(script.contains("exec"), "{sh} missing exec alias");
            assert!(
                script.contains("session"),
                "{sh} missing session subcommand"
            );
            assert!(
                script.contains("list"),
                "{sh} missing nested list subcommand"
            );
            if sh.eq_ignore_ascii_case("fish") {
                assert!(script.contains("-l cd"), "{sh} missing -l cd flag");
                assert!(script.contains("-l fmt"), "{sh} missing -l fmt flag alias");
                assert!(script.contains("-s C"), "{sh} missing -s C short flag");
                assert!(script.contains("-s c"), "{sh} missing -s c short flag");
                assert!(
                    script.contains("-s V"),
                    "{sh} missing -s V short flag alias"
                );
            } else {
                assert!(script.contains("--cd"), "{sh} missing --cd flag");
                assert!(script.contains("--fmt"), "{sh} missing --fmt flag alias");
                assert!(script.contains("-C"), "{sh} missing -C short flag");
                assert!(script.contains("-c"), "{sh} missing -c short flag");
                assert!(script.contains("-V"), "{sh} missing -V short flag alias");
            }
            assert!(script.contains("json"), "{sh} missing json enum value");
            assert!(script.contains("text"), "{sh} missing text enum value");
            assert!(script.contains("auto"), "{sh} missing auto enum value");
            assert!(script.contains("always"), "{sh} missing always enum value");
            assert!(script.contains("never"), "{sh} missing never enum value");

            assert!(!script.contains("secret-cmd"), "{sh} leaked hidden command");
            assert!(
                !script.contains("secret-opt"),
                "{sh} leaked hidden command's arg"
            );
            assert!(!script.contains("secret-flag"), "{sh} leaked hidden flag");
            assert!(
                !script.contains("hidden-nested"),
                "{sh} leaked hidden nested subcommand"
            );
            assert!(
                !script.contains("hidden-sub-alias"),
                "{sh} leaked hidden subcommand alias"
            );
            assert!(
                !script.contains("hidden-flag-alias"),
                "{sh} leaked hidden flag alias"
            );
            assert!(
                !script.contains("secret-fmt"),
                "{sh} leaked hidden possible value"
            );
        }
    }

    #[test]
    fn descriptions_are_single_line_without_raw_newlines() {
        let cli = sample_cli();
        for sh in ["bash", "zsh", "fish", "powershell", "elvish"] {
            let script = generate(&cli, sh, &["freedas"]).unwrap();
            assert!(
                !script.contains("Change working 'dir'\nand continue"),
                "{sh} kept raw newline in help"
            );
            if sh != "bash" {
                assert!(
                    script.contains("Change working") && script.contains("and continue"),
                    "{sh} lost collapsed help text"
                );
            }
        }
    }

    #[test]
    fn bash_passes_syntax_and_runtime_completion() {
        let cli = sample_cli();
        let script = generate(&cli, "bash", &["freedas", "fd"]).unwrap();
        assert!(script.contains("compopt -o default"));
        assert!(script.contains("complete -F"));

        run_syntax_check("bash", &["-n"], &script);

        let runtime_probe = format!(
            "{script}\n\
            COMP_WORDS=(freedas '')\n\
            COMP_CWORD=1\n\
            __freedas_complete\n\
            printf 'ROOT:%s\\n' \"${{COMPREPLY[*]}}\"\n\
            COMP_WORDS=(freedas session '')\n\
            COMP_CWORD=2\n\
            __freedas_complete\n\
            printf 'SESSION:%s\\n' \"${{COMPREPLY[*]}}\"\n\
            COMP_WORDS=(freedas exec --format '')\n\
            COMP_CWORD=3\n\
            __freedas_complete\n\
            printf 'FMT:%s\\n' \"${{COMPREPLY[*]}}\"\n\
            COMP_WORDS=(freedas run --format=j)\n\
            COMP_CWORD=2\n\
            __freedas_complete\n\
            printf 'EQ:%s\\n' \"${{COMPREPLY[*]}}\"\n\
            COMP_WORDS=(freedas --cd /tmp session list --)\n\
            COMP_CWORD=5\n\
            __freedas_complete\n\
            printf 'LISTFLAG:%s\\n' \"${{COMPREPLY[*]}}\"\n"
        );
        let output = ProcCommand::new("bash")
            .arg("-c")
            .arg(runtime_probe)
            .output()
            .expect("run bash completion probe");
        assert!(
            output.status.success(),
            "bash runtime probe failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let root_line = stdout.lines().find(|l| l.starts_with("ROOT:")).unwrap();
        assert!(
            root_line.contains("run")
                && root_line.contains("exec")
                && root_line.contains("session")
        );
        let session_line = stdout.lines().find(|l| l.starts_with("SESSION:")).unwrap();
        assert!(session_line.contains("list"));
        assert!(!session_line.contains("run"));
        let fmt_line = stdout.lines().find(|l| l.starts_with("FMT:")).unwrap();
        assert!(fmt_line.contains("json") && fmt_line.contains("text"));
        assert!(!fmt_line.contains("--cd"));
        let eq_line = stdout.lines().find(|l| l.starts_with("EQ:")).unwrap();
        assert!(eq_line.contains("--format=json"));
        let list_line = stdout.lines().find(|l| l.starts_with("LISTFLAG:")).unwrap();
        assert!(list_line.contains("--all") && list_line.contains("--cd"));
    }

    #[test]
    fn zsh_has_compdef_and_passes_syntax_when_installed() {
        let cli = sample_cli();
        let script = generate(&cli, "zsh", &["freedas", "fd"]).unwrap();
        assert!(script.starts_with("#compdef freedas fd\n"));
        assert!(script.contains("_arguments"));
        assert!(script.contains("_describe"));
        if command_exists("zsh") {
            run_syntax_check("zsh", &["-n"], &script);
        }
    }

    #[test]
    fn fish_has_seen_subcommand_conditions_and_passes_syntax_when_installed() {
        let cli = sample_cli();
        let script = generate(&cli, "fish", &["freedas", "fd"]).unwrap();
        assert!(script.contains("-n 'not __fish_seen_subcommand_from"));
        assert!(script.contains("__fish_seen_subcommand_from session"));
        assert!(script.contains("-xa 'json text'"));
        if command_exists("fish") {
            run_syntax_check("fish", &["-n"], &script);
        }
    }

    #[test]
    fn powershell_registers_completer_and_passes_syntax_when_installed() {
        let cli = sample_cli();
        let script = generate(&cli, "pwsh", &["freedas", "fd"]).unwrap();
        assert!(script.contains("Register-ArgumentCompleter"));
        assert!(script.contains("CommandElements"));
        assert!(script.contains("CompletionResult"));
        if command_exists("pwsh") {
            let escaped = script.replace('\'', "''");
            let check = format!(
                "$errs = $null; [void][System.Management.Automation.Language.Parser]::ParseInput('{escaped}', [ref]$null, [ref]$errs); if ($errs.Count -gt 0) {{ $errs | ForEach-Object {{ Write-Error $_ }}; exit 1 }}"
            );
            run_syntax_check("pwsh", &["-NoProfile", "-Command", &check], "");
        }
    }

    #[test]
    fn elvish_sets_arg_completer_and_passes_syntax_when_installed() {
        let cli = sample_cli();
        let script = generate(&cli, "elvish", &["freedas", "fd"]).unwrap();
        assert!(script.contains("set edit:completion:arg-completer[freedas] ="));
        assert!(script.contains("set edit:completion:arg-completer[fd] ="));
        if command_exists("elvish") {
            run_syntax_check("elvish", &["-compileonly"], &script);
        }
    }

    #[test]
    fn empty_bin_names_falls_back_to_command_name() {
        let cli = sample_cli();
        let script = generate(&cli, "bash", &[]).unwrap();
        assert!(script.contains("complete -F __freedas_complete 'freedas'"));
    }

    #[test]
    fn positional_possible_values_and_three_level_nesting_work() {
        let cli = Command::new("ctl").subcommand(
            Command::new("org").subcommand(
                Command::new("repo").subcommand(
                    Command::new("sync")
                        .arg(Arg::new("target").value_parser(["upstream", "origin"]))
                        .arg(
                            Arg::new("dry-run")
                                .long("dry-run")
                                .action(ArgAction::SetTrue),
                        ),
                ),
            ),
        );
        for sh in ["bash", "zsh", "fish", "pwsh", "elvish"] {
            let script = generate(&cli, sh, &["ctl"]).unwrap();
            assert!(script.contains("org"), "{sh} missing org");
            assert!(script.contains("repo"), "{sh} missing repo");
            assert!(script.contains("sync"), "{sh} missing sync");
            assert!(script.contains("upstream"), "{sh} missing upstream");
            assert!(script.contains("origin"), "{sh} missing origin");
            assert!(
                if sh == "fish" {
                    script.contains("-l dry-run")
                } else {
                    script.contains("--dry-run")
                },
                "{sh} missing dry-run"
            );
        }
        let bash = generate(&cli, "bash", &["ctl"]).unwrap();
        run_syntax_check("bash", &["-n"], &bash);
        if command_exists("zsh") {
            let zsh = generate(&cli, "zsh", &["ctl"]).unwrap();
            run_syntax_check("zsh", &["-n"], &zsh);
        }
    }

    #[test]
    fn fish_conditions_are_non_contradictory() {
        let cli = sample_cli();
        let script = generate(&cli, "fish", &["freedas"]).unwrap();
        for line in script.lines() {
            let Some(rest) = line.split(" -n '").nth(1) else {
                continue;
            };
            let cond = rest.split('\'').next().unwrap_or("");
            let mut required = BTreeSet::new();
            let mut forbidden = BTreeSet::new();
            for clause in cond.split("; and ") {
                if let Some(toks) = clause.strip_prefix("not __fish_seen_subcommand_from ") {
                    for t in toks.split_whitespace() {
                        forbidden.insert(t);
                    }
                } else if let Some(toks) = clause.strip_prefix("__fish_seen_subcommand_from ") {
                    let group: Vec<&str> = toks.split_whitespace().collect();
                    if group.len() == 1 {
                        required.insert(group[0]);
                    }
                }
            }
            for r in required {
                assert!(
                    !forbidden.contains(r),
                    "contradictory fish condition `{cond}` requires and forbids `{r}`"
                );
            }
        }
    }

    #[test]
    fn value_hint_other_avoids_file_completion_in_zsh_and_bash() {
        let cli = Command::new("freedas")
            .arg(
                Arg::new("model")
                    .long("model")
                    .short('m')
                    .value_name("MODEL")
                    .value_hint(clap::ValueHint::Other),
            )
            .arg(
                Arg::new("sandbox")
                    .long("sandbox")
                    .short('s')
                    .value_name("POLICY")
                    .value_parser(["read-only", "workspace-write", "full-access"]),
            );

        let zsh = generate(&cli, "zsh", &["freedas"]).unwrap();
        assert!(zsh.contains(":MODEL: "), "{zsh}");
        assert!(!zsh.contains(":MODEL:_files"), "{zsh}");
        assert!(
            zsh.contains(":POLICY:(read-only workspace-write full-access)"),
            "{zsh}"
        );
        if command_exists("zsh") {
            run_syntax_check("zsh", &["-n"], &zsh);
        }

        let bash = generate(&cli, "bash", &["freedas"]).unwrap();
        run_syntax_check("bash", &["-n"], &bash);
        assert!(
            bash.contains("0:'--model'|0:'-m') return 0 ;;"),
            "expected bash --model to suppress default file fallback: {bash}"
        );
        assert!(
            bash.contains("0:'--model') return 0 ;;"),
            "expected bash --model= to suppress default file fallback: {bash}"
        );
        let probe = format!(
            "{bash}\n\
            COMP_WORDS=(freedas --model '')\n\
            COMP_CWORD=2\n\
            __freedas_complete\n\
            printf 'MODEL:%s\\n' \"${{COMPREPLY[*]}}\"\n\
            COMP_WORDS=(freedas --sandbox '')\n\
            COMP_CWORD=2\n\
            __freedas_complete\n\
            printf 'SANDBOX:%s\\n' \"${{COMPREPLY[*]}}\"\n"
        );
        let output = ProcCommand::new("bash")
            .arg("-c")
            .arg(probe)
            .output()
            .expect("run bash value_hint probe");
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        let model_line = stdout.lines().find(|l| l.starts_with("MODEL:")).unwrap();
        assert_eq!(model_line, "MODEL:");
        let sb_line = stdout.lines().find(|l| l.starts_with("SANDBOX:")).unwrap();
        assert!(
            sb_line.contains("read-only")
                && sb_line.contains("workspace-write")
                && sb_line.contains("full-access"),
            "{sb_line}"
        );
    }
}
