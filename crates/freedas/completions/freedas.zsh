#compdef freedas

_freedas_cmd_255() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_254() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_253() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_252() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_251() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_250() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'run'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'run') _freedas_cmd_251 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_249() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_248() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_247() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_246() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_245() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_244() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'show'
                'forget'
                'export'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_245 && ret=0 ;;
                'show') _freedas_cmd_246 && ret=0 ;;
                'forget') _freedas_cmd_247 && ret=0 ;;
                'export') _freedas_cmd_248 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_243() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_242() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_241() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'explain'
                'stats'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'explain') _freedas_cmd_242 && ret=0 ;;
                'stats') _freedas_cmd_243 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_240() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_239() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_238() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_237() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_236() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_235() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'start'
                'stop'
                'share'
                'unshare'
                'status'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'start') _freedas_cmd_236 && ret=0 ;;
                'stop') _freedas_cmd_237 && ret=0 ;;
                'share') _freedas_cmd_238 && ret=0 ;;
                'unshare') _freedas_cmd_239 && ret=0 ;;
                'status') _freedas_cmd_240 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_234() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_233() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_232() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_231() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_230() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_229() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'use'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_230 && ret=0 ;;
                'use') _freedas_cmd_231 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_228() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_227() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_226() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_225() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'login'
                'list'
                'logout'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'login') _freedas_cmd_226 && ret=0 ;;
                'list') _freedas_cmd_227 && ret=0 ;;
                'logout') _freedas_cmd_228 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_224() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_223() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_222() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_221() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_220() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'remove'
                'update'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_221 && ret=0 ;;
                'remove') _freedas_cmd_222 && ret=0 ;;
                'update') _freedas_cmd_223 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_219() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_218() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_217() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_216() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_215() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_214() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_213() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_212() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List configured MCP servers'
                'get:Show details for one configured MCP server'
                'add:Add an MCP server entry to config'
                'remove:Remove an MCP server entry from config'
                'auth:Authenticate with an MCP server'
                'logout:Remove stored credentials for an MCP server'
                'debug:Connect to an MCP server and list its tools and prompts'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_213 && ret=0 ;;
                'get') _freedas_cmd_214 && ret=0 ;;
                'add') _freedas_cmd_215 && ret=0 ;;
                'remove') _freedas_cmd_216 && ret=0 ;;
                'auth') _freedas_cmd_217 && ret=0 ;;
                'logout') _freedas_cmd_218 && ret=0 ;;
                'debug') _freedas_cmd_219 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_211() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_210() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_209() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_208() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_207() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'push'
                'pull'
                'forget'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_208 && ret=0 ;;
                'push') _freedas_cmd_209 && ret=0 ;;
                'pull') _freedas_cmd_210 && ret=0 ;;
                'forget') _freedas_cmd_211 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_206() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_205() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_204() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'create'
                'list'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'create') _freedas_cmd_205 && ret=0 ;;
                'list') _freedas_cmd_206 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_203() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_202() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_201() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_200() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_199() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_198() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_197() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_196() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_195() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_194() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_193() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List saved sessions for the current project'
                'delete:Permanently delete a session by ID'
                'archive:Archive a session by ID'
                'unarchive:Unarchive a session by ID'
                'fork:Fork an existing session into a new session'
                'rename:Rename a session'\''s title'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_194 && ret=0 ;;
                'delete') _freedas_cmd_195 && ret=0 ;;
                'archive') _freedas_cmd_196 && ret=0 ;;
                'unarchive') _freedas_cmd_197 && ret=0 ;;
                'fork') _freedas_cmd_198 && ret=0 ;;
                'rename') _freedas_cmd_199 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_192() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_191() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_190() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_189() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'check:Check how loaded `.rules` evaluate a command'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'check') _freedas_cmd_190 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_188() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_187() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_186() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_185() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_184() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_183() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_182() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_181() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_180() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_179() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_178() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List known feature toggles and their effective state'
                'enable:Enable a feature toggle in config'
                'disable:Disable a feature toggle in config'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_179 && ret=0 ;;
                'enable') _freedas_cmd_180 && ret=0 ;;
                'disable') _freedas_cmd_181 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_177() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_176() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_175() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'status:Show current authentication status'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'status') _freedas_cmd_176 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_174() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_173() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_172() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_171() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_170() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_169() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_168() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_167() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'resume:Resume a previous session headlessly with a prompt'
                'fork:Fork a previous session and send a prompt headlessly'
                'review:Run a non-interactive code review'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'resume') _freedas_cmd_168 && ret=0 ;;
                'fork') _freedas_cmd_169 && ret=0 ;;
                'review') _freedas_cmd_170 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_166() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'run:Run one task headlessly'
                'review:Run a non-interactive code review against uncommitted changes, a branch, or a commit'
                'resume:Resume a previous interactive session'
                'fork:Fork a previous session and open it interactively'
                'apply:Apply the latest diff from a session to the working tree'
                'login:Authenticate with a provider or check login status'
                'logout:Remove stored provider credentials'
                'features:Inspect or toggle configuration feature flags'
                'archive:Archive a saved session by ID'
                'unarchive:Unarchive a saved session by ID'
                'delete:Delete a saved session by ID'
                'doctor:Diagnose local installation, config, credentials, sandbox, and storage health'
                'sandbox:Run a command inside Freedas'\''s OS sandbox'
                'completion:Generate shell completion scripts (bash, zsh, fish, powershell, elvish)'
                'hooks:Inspect or test lifecycle hooks (`hooks.json`)'
                'execpolicy:Evaluate prefix execution policy rules (`.rules`)'
                'attach:Stream live events from a running server'
                'pr:Check out a pull request and start'
                'session:Session management'
                'export:Export a session as JSON'
                'import:Import a session JSON file'
                'stats:Token and cost statistics'
                'sync:Preview or apply import of instruction/skill files'
                'agent:Agent management'
                'skill:Skill registry'
                'mcp:MCP server management'
                'plugin:Plugins'
                'models:List models'
                'providers:Provider credentials'
                'workspace:Workspace selection'
                'web:Start the local web interface'
                'serve:Start the headless server'
                'acp:Agent Client Protocol server over stdio'
                'relay:Remote control relay'
                'router:Router diagnostics'
                'memory:Memory management'
                'rules:Print instructions for external coding agents invoking freedas'
                'bench:Benchmark harness'
                'debug:Print data/config/state paths, config layers, or prompt preview'
                'upgrade:Upgrade to the latest version'
                'uninstall:Uninstall'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'run') _freedas_cmd_167 && ret=0 ;;
                'review') _freedas_cmd_171 && ret=0 ;;
                'resume') _freedas_cmd_172 && ret=0 ;;
                'fork') _freedas_cmd_173 && ret=0 ;;
                'apply') _freedas_cmd_174 && ret=0 ;;
                'login') _freedas_cmd_175 && ret=0 ;;
                'logout') _freedas_cmd_177 && ret=0 ;;
                'features') _freedas_cmd_178 && ret=0 ;;
                'archive') _freedas_cmd_182 && ret=0 ;;
                'unarchive') _freedas_cmd_183 && ret=0 ;;
                'delete') _freedas_cmd_184 && ret=0 ;;
                'doctor') _freedas_cmd_185 && ret=0 ;;
                'sandbox') _freedas_cmd_186 && ret=0 ;;
                'completion') _freedas_cmd_187 && ret=0 ;;
                'hooks') _freedas_cmd_188 && ret=0 ;;
                'execpolicy') _freedas_cmd_189 && ret=0 ;;
                'attach') _freedas_cmd_191 && ret=0 ;;
                'pr') _freedas_cmd_192 && ret=0 ;;
                'session') _freedas_cmd_193 && ret=0 ;;
                'export') _freedas_cmd_200 && ret=0 ;;
                'import') _freedas_cmd_201 && ret=0 ;;
                'stats') _freedas_cmd_202 && ret=0 ;;
                'sync') _freedas_cmd_203 && ret=0 ;;
                'agent') _freedas_cmd_204 && ret=0 ;;
                'skill') _freedas_cmd_207 && ret=0 ;;
                'mcp') _freedas_cmd_212 && ret=0 ;;
                'plugin') _freedas_cmd_220 && ret=0 ;;
                'models') _freedas_cmd_224 && ret=0 ;;
                'providers') _freedas_cmd_225 && ret=0 ;;
                'workspace') _freedas_cmd_229 && ret=0 ;;
                'web') _freedas_cmd_232 && ret=0 ;;
                'serve') _freedas_cmd_233 && ret=0 ;;
                'acp') _freedas_cmd_234 && ret=0 ;;
                'relay') _freedas_cmd_235 && ret=0 ;;
                'router') _freedas_cmd_241 && ret=0 ;;
                'memory') _freedas_cmd_244 && ret=0 ;;
                'rules') _freedas_cmd_249 && ret=0 ;;
                'bench') _freedas_cmd_250 && ret=0 ;;
                'debug') _freedas_cmd_252 && ret=0 ;;
                'upgrade') _freedas_cmd_253 && ret=0 ;;
                'uninstall') _freedas_cmd_254 && ret=0 ;;
                'help') _freedas_cmd_255 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_165() {
    local ret=1
    _arguments -s -S \
        '--keep-config' \
        '--keep-data' \
        '--yes[Delete without the interactive confirmation]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_164() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:VERSION:_files' \
        && ret=0
    return ret
}

_freedas_cmd_163() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:WHAT:(paths config prompt layers db)' \
        '2:PROMPT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_162() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_161() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_160() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'run'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'run') _freedas_cmd_161 && ret=0 ;;
                'help') _freedas_cmd_162 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_159() {
    local ret=1
    _arguments -s -S \
        '--suite=:SUITE:_files' \
        '--repeat=:REPEAT:_files' \
        '--router=:ROUTER:(static learned off)' \
        '--model=:MODEL: ' \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_158() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'run'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'run') _freedas_cmd_159 && ret=0 ;;
                'help') _freedas_cmd_160 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_157() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_156() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_155() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_154() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_153() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_152() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_151() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'show'
                'forget'
                'export'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_152 && ret=0 ;;
                'show') _freedas_cmd_153 && ret=0 ;;
                'forget') _freedas_cmd_154 && ret=0 ;;
                'export') _freedas_cmd_155 && ret=0 ;;
                'help') _freedas_cmd_156 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_150() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_149() {
    local ret=1
    _arguments -s -S \
        '--global' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_148() {
    local ret=1
    _arguments -s -S \
        '--global' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_147() {
    local ret=1
    _arguments -s -S \
        '--global[Include every project'\''s memories, not just this project'\''s]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_146() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'show'
                'forget'
                'export'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_147 && ret=0 ;;
                'show') _freedas_cmd_148 && ret=0 ;;
                'forget') _freedas_cmd_149 && ret=0 ;;
                'export') _freedas_cmd_150 && ret=0 ;;
                'help') _freedas_cmd_151 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_145() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_144() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_143() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_142() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'explain'
                'stats'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'explain') _freedas_cmd_143 && ret=0 ;;
                'stats') _freedas_cmd_144 && ret=0 ;;
                'help') _freedas_cmd_145 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_141() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_140() {
    local ret=1
    _arguments -s -S \
        '--last' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_139() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'explain'
                'stats'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'explain') _freedas_cmd_140 && ret=0 ;;
                'stats') _freedas_cmd_141 && ret=0 ;;
                'help') _freedas_cmd_142 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_138() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_137() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_136() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_135() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_134() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_133() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_132() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'start'
                'stop'
                'share'
                'unshare'
                'status'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'start') _freedas_cmd_133 && ret=0 ;;
                'stop') _freedas_cmd_134 && ret=0 ;;
                'share') _freedas_cmd_135 && ret=0 ;;
                'unshare') _freedas_cmd_136 && ret=0 ;;
                'status') _freedas_cmd_137 && ret=0 ;;
                'help') _freedas_cmd_138 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_131() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_130() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_129() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_128() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_127() {
    local ret=1
    _arguments -s -S \
        '--foreground' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_126() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'start'
                'stop'
                'share'
                'unshare'
                'status'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'start') _freedas_cmd_127 && ret=0 ;;
                'stop') _freedas_cmd_128 && ret=0 ;;
                'share') _freedas_cmd_129 && ret=0 ;;
                'unshare') _freedas_cmd_130 && ret=0 ;;
                'status') _freedas_cmd_131 && ret=0 ;;
                'help') _freedas_cmd_132 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_125() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_124() {
    local ret=1
    _arguments -s -S \
        '--port=:PORT:_files' \
        '--hostname=:HOSTNAME:_files' \
        '*--cors=:CORS:_files' \
        '--allow-remote[Bind a non-loopback address. Requires FREEDAS_SERVER_TOKEN]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_123() {
    local ret=1
    _arguments -s -S \
        '--port=:PORT:_files' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_122() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_121() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_120() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_119() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'use'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_120 && ret=0 ;;
                'use') _freedas_cmd_121 && ret=0 ;;
                'help') _freedas_cmd_122 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_118() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:SLUG:_files' \
        && ret=0
    return ret
}

_freedas_cmd_117() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_116() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'use'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_117 && ret=0 ;;
                'use') _freedas_cmd_118 && ret=0 ;;
                'help') _freedas_cmd_119 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_115() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_114() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_113() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_112() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_111() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'login'
                'list'
                'logout'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'login') _freedas_cmd_112 && ret=0 ;;
                'list') _freedas_cmd_113 && ret=0 ;;
                'logout') _freedas_cmd_114 && ret=0 ;;
                'help') _freedas_cmd_115 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_110() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:PROVIDER:_files' \
        && ret=0
    return ret
}

_freedas_cmd_109() {
    local ret=1
    _arguments -s -S \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_108() {
    local ret=1
    _arguments -s -S \
        '--with-api-key[Read API key from stdin when piped, or prompt masked on a TTY]' \
        '--device-auth[Use OAuth device-code authorization flow when supported]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:PROVIDER:_files' \
        && ret=0
    return ret
}

_freedas_cmd_107() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'login'
                'list'
                'logout'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'login') _freedas_cmd_108 && ret=0 ;;
                'list') _freedas_cmd_109 && ret=0 ;;
                'logout') _freedas_cmd_110 && ret=0 ;;
                'help') _freedas_cmd_111 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_106() {
    local ret=1
    _arguments -s -S \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_105() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_104() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_103() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_102() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_101() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'remove'
                'update'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_102 && ret=0 ;;
                'remove') _freedas_cmd_103 && ret=0 ;;
                'update') _freedas_cmd_104 && ret=0 ;;
                'help') _freedas_cmd_105 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_100() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_99() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_98() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_97() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '--global' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'remove'
                'update'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_98 && ret=0 ;;
                'remove') _freedas_cmd_99 && ret=0 ;;
                'update') _freedas_cmd_100 && ret=0 ;;
                'help') _freedas_cmd_101 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_96() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_95() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_94() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_93() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_92() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_91() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_90() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_89() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_88() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List configured MCP servers'
                'get:Show details for one configured MCP server'
                'add:Add an MCP server entry to config'
                'remove:Remove an MCP server entry from config'
                'auth:Authenticate with an MCP server'
                'logout:Remove stored credentials for an MCP server'
                'debug:Connect to an MCP server and list its tools and prompts'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_89 && ret=0 ;;
                'get') _freedas_cmd_90 && ret=0 ;;
                'add') _freedas_cmd_91 && ret=0 ;;
                'remove') _freedas_cmd_92 && ret=0 ;;
                'auth') _freedas_cmd_93 && ret=0 ;;
                'logout') _freedas_cmd_94 && ret=0 ;;
                'debug') _freedas_cmd_95 && ret=0 ;;
                'help') _freedas_cmd_96 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_87() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_86() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_85() {
    local ret=1
    _arguments -s -S \
        '--oauth-client-id=:CLIENT_ID:_files' \
        '--oauth-client-secret=:CLIENT_SECRET:_files' \
        '*--scopes=:SCOPE,SCOPE:_files' \
        '--no-browser' \
        '--device-auth' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_84() {
    local ret=1
    _arguments -s -S \
        '--global[Remove from user global config instead of project config]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_83() {
    local ret=1
    _arguments -s -S \
        '--url=:URL:_files' \
        '*--env=[Environment variables for stdio servers (`KEY=VAL`, repeatable)]:KEY=VAL:_files' \
        '--bearer-token-env-var=[Env var holding a bearer token for HTTP servers]:ENV_VAR:_files' \
        '--global[Write to user global config instead of project config]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        '*:COMMAND:_files' \
        && ret=0
    return ret
}

_freedas_cmd_82() {
    local ret=1
    _arguments -s -S \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_81() {
    local ret=1
    _arguments -s -S \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_80() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List configured MCP servers'
                'get:Show details for one configured MCP server'
                'add:Add an MCP server entry to config'
                'remove:Remove an MCP server entry from config'
                'auth:Authenticate with an MCP server'
                'login:Authenticate with an MCP server'
                'logout:Remove stored credentials for an MCP server'
                'debug:Connect to an MCP server and list its tools and prompts'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_81 && ret=0 ;;
                'get') _freedas_cmd_82 && ret=0 ;;
                'add') _freedas_cmd_83 && ret=0 ;;
                'remove') _freedas_cmd_84 && ret=0 ;;
                'auth'|'login') _freedas_cmd_85 && ret=0 ;;
                'logout') _freedas_cmd_86 && ret=0 ;;
                'debug') _freedas_cmd_87 && ret=0 ;;
                'help') _freedas_cmd_88 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_79() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_78() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_77() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_76() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_75() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_74() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'push'
                'pull'
                'forget'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_75 && ret=0 ;;
                'push') _freedas_cmd_76 && ret=0 ;;
                'pull') _freedas_cmd_77 && ret=0 ;;
                'forget') _freedas_cmd_78 && ret=0 ;;
                'help') _freedas_cmd_79 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_73() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_72() {
    local ret=1
    _arguments -s -S \
        '--global' \
        '--force' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_71() {
    local ret=1
    _arguments -s -S \
        '--dir=:DIR:_files -/' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NAME:_files' \
        && ret=0
    return ret
}

_freedas_cmd_70() {
    local ret=1
    _arguments -s -S \
        '--local' \
        '--auto' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_69() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list'
                'push'
                'pull'
                'forget'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_70 && ret=0 ;;
                'push') _freedas_cmd_71 && ret=0 ;;
                'pull') _freedas_cmd_72 && ret=0 ;;
                'forget') _freedas_cmd_73 && ret=0 ;;
                'help') _freedas_cmd_74 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_68() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_67() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_66() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_65() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'create'
                'list'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'create') _freedas_cmd_66 && ret=0 ;;
                'list') _freedas_cmd_67 && ret=0 ;;
                'help') _freedas_cmd_68 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_64() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_63() {
    local ret=1
    _arguments -s -S \
        '--global' \
        '--id=:ID:_files' \
        '--description=:DESCRIPTION:_files' \
        '--mode=:MODE:(primary subagent all)' \
        '--model=:MODEL: ' \
        '*--permission=[Extra rule as `action:resource=effect` (repeatable)]:PERMISSION:_files' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_62() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'create'
                'list'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'create') _freedas_cmd_63 && ret=0 ;;
                'list') _freedas_cmd_64 && ret=0 ;;
                'help') _freedas_cmd_65 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_61() {
    local ret=1
    _arguments -s -S \
        '--json' \
        '--dir=:DIR:_files -/' \
        '--memory=:MEMORY:_files' \
        '--global[Store imported memories globally (user scope) instead of the current project]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ACTION:_files' \
        && ret=0
    return ret
}

_freedas_cmd_60() {
    local ret=1
    _arguments -s -S \
        '--days=[Filter to usage within the last N days]:DAYS:_files' \
        '--tools[List tool call counts and cumulative duration]' \
        '--models[Group by recorded model with 6-decimal cost]' \
        '--project=[Filter to one project path or directory]:PROJECT:_files' \
        '--quota[Show rolling 5h and 7d quota windows and configured caps]' \
        '--json[Emit machine-readable JSON output]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_59() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:FILE:_files' \
        && ret=0
    return ret
}

_freedas_cmd_58() {
    local ret=1
    _arguments -s -S \
        '--unsanitized[Disable secret/home-path redaction (raw backup; default sanitizes)]' \
        '--output=:OUTPUT:_files' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_57() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_56() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_55() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_54() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_53() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_52() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_51() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_50() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List saved sessions for the current project'
                'delete:Permanently delete a session by ID'
                'archive:Archive a session by ID'
                'unarchive:Unarchive a session by ID'
                'fork:Fork an existing session into a new session'
                'rename:Rename a session'\''s title'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_51 && ret=0 ;;
                'delete') _freedas_cmd_52 && ret=0 ;;
                'archive') _freedas_cmd_53 && ret=0 ;;
                'unarchive') _freedas_cmd_54 && ret=0 ;;
                'fork') _freedas_cmd_55 && ret=0 ;;
                'rename') _freedas_cmd_56 && ret=0 ;;
                'help') _freedas_cmd_57 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_49() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        '2:TITLE:_files' \
        && ret=0
    return ret
}

_freedas_cmd_48() {
    local ret=1
    _arguments -s -S \
        '--at=[Optional message ID to fork at]:AT:_files' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_47() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_46() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_45() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_44() {
    local ret=1
    _arguments -s -S \
        '--all[Include archived sessions]' \
        '--archived[Show only archived sessions]' \
        '--json[Emit sessions as JSON]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_43() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List saved sessions for the current project'
                'delete:Permanently delete a session by ID'
                'archive:Archive a session by ID'
                'unarchive:Unarchive a session by ID'
                'fork:Fork an existing session into a new session'
                'rename:Rename a session'\''s title'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_44 && ret=0 ;;
                'delete') _freedas_cmd_45 && ret=0 ;;
                'archive') _freedas_cmd_46 && ret=0 ;;
                'unarchive') _freedas_cmd_47 && ret=0 ;;
                'fork') _freedas_cmd_48 && ret=0 ;;
                'rename') _freedas_cmd_49 && ret=0 ;;
                'help') _freedas_cmd_50 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_42() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:NUMBER:_files' \
        && ret=0
    return ret
}

_freedas_cmd_41() {
    local ret=1
    _arguments -s -S \
        '(--continue -c)--continue[Continue the most recent root session on the server]' \
        '(--continue -c)-c[Continue the most recent root session on the server]' \
        '(--session -S)--session=[Filter events to a specific session ID on the server]:ID: ' \
        '(--session -S)-S[Filter events to a specific session ID on the server]:ID: ' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:URL:_files' \
        && ret=0
    return ret
}

_freedas_cmd_40() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_39() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_38() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'check:Check how loaded `.rules` evaluate a command'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'check') _freedas_cmd_39 && ret=0 ;;
                'help') _freedas_cmd_40 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_37() {
    local ret=1
    _arguments -s -S \
        '*--rules=[Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied)]:PATH:_files' \
        '*-r[Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied)]:PATH:_files' \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '*:COMMAND:_files' \
        && ret=0
    return ret
}

_freedas_cmd_36() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'check:Check how loaded `.rules` evaluate a command'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'check') _freedas_cmd_37 && ret=0 ;;
                'help') _freedas_cmd_38 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_35() {
    local ret=1
    _arguments -s -S \
        '--target=:TARGET:_files' \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ACTION:_files' \
        '2:EVENT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_34() {
    local ret=1
    _arguments -s -S \
        '*--bin-name=[Binary name(s) to register completions for (defaults to `freedas`)]:NAME:_files' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:SHELL:_files' \
        && ret=0
    return ret
}

_freedas_cmd_33() {
    local ret=1
    _arguments -s -S \
        '--mode=[Sandbox posture: read-only, workspace-write, or full-access]:MODE:(read-only workspace-write full-access)' \
        '--network=[Network posture: deny or allow]:NETWORK:_files' \
        '--print-profile[Print the generated sandbox policy instead of executing]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '*:COMMAND:_files' \
        && ret=0
    return ret
}

_freedas_cmd_32() {
    local ret=1
    _arguments -s -S \
        '--json' \
        '--summary' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_31() {
    local ret=1
    _arguments -s -S \
        '(--yes -y)--yes[Skip interactive confirmation]' \
        '(--yes -y)-y[Skip interactive confirmation]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_30() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_29() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_28() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_27() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_26() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_25() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_24() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List known feature toggles and their effective state'
                'enable:Enable a feature toggle in config'
                'disable:Disable a feature toggle in config'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_25 && ret=0 ;;
                'enable') _freedas_cmd_26 && ret=0 ;;
                'disable') _freedas_cmd_27 && ret=0 ;;
                'help') _freedas_cmd_28 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_23() {
    local ret=1
    _arguments -s -S \
        '--project[Update project config instead of global user config]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:FEATURE:_files' \
        && ret=0
    return ret
}

_freedas_cmd_22() {
    local ret=1
    _arguments -s -S \
        '--project[Update project config instead of global user config]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:FEATURE:_files' \
        && ret=0
    return ret
}

_freedas_cmd_21() {
    local ret=1
    _arguments -s -S \
        '--json' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_20() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'list:List known feature toggles and their effective state'
                'enable:Enable a feature toggle in config'
                'disable:Disable a feature toggle in config'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'list') _freedas_cmd_21 && ret=0 ;;
                'enable') _freedas_cmd_22 && ret=0 ;;
                'disable') _freedas_cmd_23 && ret=0 ;;
                'help') _freedas_cmd_24 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_19() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:PROVIDER:_files' \
        && ret=0
    return ret
}

_freedas_cmd_18() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_17() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_16() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'status:Show current authentication status'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'status') _freedas_cmd_17 && ret=0 ;;
                'help') _freedas_cmd_18 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_15() {
    local ret=1
    _arguments -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        && ret=0
    return ret
}

_freedas_cmd_14() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '--with-api-key[Read API key from stdin when piped, or prompt masked on a TTY]' \
        '--device-auth[Use OAuth device-code authorization flow when supported]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'status:Show current authentication status'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'status') _freedas_cmd_15 && ret=0 ;;
                'help') _freedas_cmd_16 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_13() {
    local ret=1
    _arguments -s -S \
        '--check[Check whether the diff applies cleanly without modifying files]' \
        '--3way[Allow 3-way merge when applying conflicting hunks]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:SESSION_ID:_files' \
        && ret=0
    return ret
}

_freedas_cmd_12() {
    local ret=1
    _arguments -s -S \
        '--last[Select the most recent session without opening the picker]' \
        '--all[Include sessions across all projects]' \
        '--include-non-interactive[Include non-interactive and subagent sessions]' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '*--image=[Image(s) to attach to the initial prompt (png, jpeg, webp, gif)]:FILE:_files' \
        '*-i[Image(s) to attach to the initial prompt (png, jpeg, webp, gif)]:FILE:_files' \
        '--auto[Approve permission asks automatically]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:SESSION_ID:_files' \
        '2:PROMPT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_11() {
    local ret=1
    _arguments -s -S \
        '--last[Select the most recent session without opening the picker]' \
        '--all[Include sessions across all projects]' \
        '--include-non-interactive[Include non-interactive and subagent sessions]' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '*--image=[Image(s) to attach to the initial prompt (png, jpeg, webp, gif)]:FILE:_files' \
        '*-i[Image(s) to attach to the initial prompt (png, jpeg, webp, gif)]:FILE:_files' \
        '--auto[Approve permission asks automatically]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:SESSION_ID:_files' \
        '2:PROMPT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_10() {
    local ret=1
    _arguments -s -S \
        '--uncommitted[Review staged, unstaged, and untracked changes]' \
        '--base=[Review changes against the given base branch]:BRANCH:_files' \
        '--commit=[Review the changes introduced by a commit SHA]:SHA:_files' \
        '--title=[Optional commit title for context]:TITLE: ' \
        '--format=[Output format (`text` or `json`)]:FORMAT:(json text)' \
        '--json[Emit JSON Lines events to stdout (shorthand for `--format json`)]' \
        '--color=[Colorize terminal output (`auto`, `always`, `never`)]:COLOR:(auto always never)' \
        '(--output-last-message -o)--output-last-message=[Write the final review output to a file]:FILE:_files' \
        '(--output-last-message -o)-o[Write the final review output to a file]:FILE:_files' \
        '--ephemeral[Run in memory without persisting session files to SQLite]' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '--auto[Approve permission asks automatically (excludes explicit deny rules)]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:PROMPT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_9() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_8() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_7() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_6() {
    local ret=1
    _arguments -s -S \
        && ret=0
    return ret
}

_freedas_cmd_5() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'resume:Resume a previous session headlessly with a prompt'
                'fork:Fork a previous session and send a prompt headlessly'
                'review:Run a non-interactive code review'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'resume') _freedas_cmd_6 && ret=0 ;;
                'fork') _freedas_cmd_7 && ret=0 ;;
                'review') _freedas_cmd_8 && ret=0 ;;
                'help') _freedas_cmd_9 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas_cmd_4() {
    local ret=1
    _arguments -s -S \
        '--uncommitted[Review staged, unstaged, and untracked changes]' \
        '--base=[Review changes against the given base branch]:BRANCH:_files' \
        '--commit=[Review the changes introduced by a commit SHA]:SHA:_files' \
        '--title=[Optional commit title for context]:TITLE: ' \
        '--format=[Output format (`text` or `json`)]:FORMAT:(json text)' \
        '--json[Emit JSON Lines events to stdout (shorthand for `--format json`)]' \
        '--color=[Colorize terminal output (`auto`, `always`, `never`)]:COLOR:(auto always never)' \
        '*--image=[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '*-i[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '--output-schema=[Path to a JSON Schema file enforcing the final response shape]:FILE:_files' \
        '(--output-last-message -o)--output-last-message=[Write the final assistant message to a file]:FILE:_files' \
        '(--output-last-message -o)-o[Write the final assistant message to a file]:FILE:_files' \
        '--ephemeral[Run in memory without persisting session files to SQLite]' \
        '--skip-git-repo-check[Allow running outside a git repository or trusted directory]' \
        '--ignore-user-config[Ignore user global config files (auth and DB remain available)]' \
        '--ignore-rules[Ignore user execpolicy `.rules` files]' \
        '--worktree=[Run inside a git worktree (optional branch/worktree name)]::NAME: ' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '--auto[Approve permission asks automatically (excludes explicit deny rules)]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:PROMPT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_3() {
    local ret=1
    _arguments -s -S \
        '--last[Fork the most recent session]' \
        '--all[Search across all projects when selecting --last]' \
        '--include-non-interactive[Include non-interactive and subagent sessions]' \
        '--format=[Output format (`text` or `json`)]:FORMAT:(json text)' \
        '--json[Emit JSON Lines events to stdout (shorthand for `--format json`)]' \
        '--color=[Colorize terminal output (`auto`, `always`, `never`)]:COLOR:(auto always never)' \
        '*--image=[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '*-i[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '--output-schema=[Path to a JSON Schema file enforcing the final response shape]:FILE:_files' \
        '(--output-last-message -o)--output-last-message=[Write the final assistant message to a file]:FILE:_files' \
        '(--output-last-message -o)-o[Write the final assistant message to a file]:FILE:_files' \
        '--ephemeral[Run in memory without persisting session files to SQLite]' \
        '--skip-git-repo-check[Allow running outside a git repository or trusted directory]' \
        '--ignore-user-config[Ignore user global config files (auth and DB remain available)]' \
        '--ignore-rules[Ignore user execpolicy `.rules` files]' \
        '--title=[Custom title for the session]:TITLE: ' \
        '--worktree=[Run inside a git worktree (optional branch/worktree name)]::NAME: ' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '--auto[Approve permission asks automatically (excludes explicit deny rules)]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:SESSION_ID:_files' \
        '2:PROMPT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_2() {
    local ret=1
    _arguments -s -S \
        '--last[Resume the most recent session]' \
        '--all[Search across all projects when selecting --last]' \
        '--include-non-interactive[Include non-interactive and subagent sessions]' \
        '--format=[Output format (`text` or `json`)]:FORMAT:(json text)' \
        '--json[Emit JSON Lines events to stdout (shorthand for `--format json`)]' \
        '--color=[Colorize terminal output (`auto`, `always`, `never`)]:COLOR:(auto always never)' \
        '*--image=[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '*-i[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '--output-schema=[Path to a JSON Schema file enforcing the final response shape]:FILE:_files' \
        '(--output-last-message -o)--output-last-message=[Write the final assistant message to a file]:FILE:_files' \
        '(--output-last-message -o)-o[Write the final assistant message to a file]:FILE:_files' \
        '--ephemeral[Run in memory without persisting session files to SQLite]' \
        '--skip-git-repo-check[Allow running outside a git repository or trusted directory]' \
        '--ignore-user-config[Ignore user global config files (auth and DB remain available)]' \
        '--ignore-rules[Ignore user execpolicy `.rules` files]' \
        '--title=[Custom title for the session]:TITLE: ' \
        '--worktree=[Run inside a git worktree (optional branch/worktree name)]::NAME: ' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '--auto[Approve permission asks automatically (excludes explicit deny rules)]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1:SESSION_ID:_files' \
        '2:PROMPT:_files' \
        && ret=0
    return ret
}

_freedas_cmd_1() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '--format=[Output format (`text` or `json`)]:FORMAT:(json text)' \
        '--json[Emit JSON Lines events to stdout (shorthand for `--format json`)]' \
        '--color=[Colorize terminal output (`auto`, `always`, `never`)]:COLOR:(auto always never)' \
        '*--file=[File(s) to append to the prompt (repeatable)]:FILE:_files' \
        '*-f[File(s) to append to the prompt (repeatable)]:FILE:_files' \
        '*--image=[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '*-i[Image(s) to attach to the prompt (png, jpeg, webp, gif)]:IMAGE:_files' \
        '--output-schema=[Path to a JSON Schema file enforcing the final response shape]:FILE:_files' \
        '(--output-last-message -o)--output-last-message=[Write the final assistant message to a file]:FILE:_files' \
        '(--output-last-message -o)-o[Write the final assistant message to a file]:FILE:_files' \
        '--ephemeral[Run in memory without persisting session files to SQLite]' \
        '--skip-git-repo-check[Allow running outside a git repository or trusted directory]' \
        '--ignore-user-config[Ignore user global config files (auth and DB remain available)]' \
        '--ignore-rules[Ignore user execpolicy `.rules` files]' \
        '--attach=[Attach to a running Freedas server URL instead of running locally]:URL: ' \
        '--title=[Custom title for the session]:TITLE: ' \
        '--worktree=[Run inside a git worktree (optional branch/worktree name)]::NAME: ' \
        '(--continue -c)--continue[Continue the most recent session in this project]' \
        '(--continue -c)-c[Continue the most recent session in this project]' \
        '(--session -S)--session=[Resume a specific session ID]:ID: ' \
        '(--session -S)-S[Resume a specific session ID]:ID: ' \
        '--fork[Fork the target session before running]' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '--auto[Approve permission asks automatically (excludes explicit deny rules)]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'resume:Resume a previous session headlessly with a prompt'
                'fork:Fork a previous session and send a prompt headlessly'
                'review:Run a non-interactive code review'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'resume') _freedas_cmd_2 && ret=0 ;;
                'fork') _freedas_cmd_3 && ret=0 ;;
                'review') _freedas_cmd_4 && ret=0 ;;
                'help') _freedas_cmd_5 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

_freedas() {
    local context state state_descr line
    typeset -A opt_args
    local ret=1
    _arguments -C -s -S \
        '(--cd -C)--cd=[Working directory override]:DIR:_files -/' \
        '(--cd -C)-C[Working directory override]:DIR:_files -/' \
        '(--profile -p)--profile=[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '(--profile -p)-p[Named configuration profile from freedas.jsonc]:PROFILE: ' \
        '*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '*--set=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: ' \
        '(--sandbox -s)--sandbox=[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '(--sandbox -s)-s[Sandbox filesystem posture: read-only, workspace-write, or full-access]:POLICY:(read-only workspace-write full-access)' \
        '*--add-dir=[Extra writable directory for the sandbox (repeatable)]:DIR:_files -/' \
        '--full-auto[Convenience alias for `--auto --sandbox workspace-write`]' \
        '--no-alt-screen[Disable alternate screen buffer in the TUI (inline viewport)]' \
        '--oss[Use a local open-weight model server (Ollama or LM Studio)]' \
        '--local-provider=[Select local open-weight provider (`ollama` or `lmstudio`)]:PROVIDER:(ollama lmstudio lm-studio)' \
        '--strict-config[Fail when config files or overrides contain unknown keys]' \
        '(--continue -c)--continue[Continue the most recent session in this project]' \
        '(--continue -c)-c[Continue the most recent session in this project]' \
        '(--session -S)--session=[Resume a specific session ID]:ID: ' \
        '(--session -S)-S[Resume a specific session ID]:ID: ' \
        '--fork[Fork the target session before launching the TUI]' \
        '--worktree=[Run inside a git worktree]::WORKTREE: ' \
        '--agent=[Primary agent for the session]:AGENT: ' \
        '(--model -m)--model=[Pin the model as `provider/model`]:MODEL: ' \
        '(--model -m)-m[Pin the model as `provider/model`]:MODEL: ' \
        '--variant=[Reasoning variant for the model]:VARIANT: ' \
        '*--image=[Image(s) to attach to the initial prompt (png, jpeg, webp, gif)]:FILE:_files' \
        '*-i[Image(s) to attach to the initial prompt (png, jpeg, webp, gif)]:FILE:_files' \
        '--auto[Approve permission asks automatically (excludes explicit deny rules)]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--dangerously-bypass-approvals-and-sandbox[Disable all permission approvals and OS sandbox isolation]' \
        '(--dangerously-bypass-approvals-and-sandbox --yolo)--yolo[Disable all permission approvals and OS sandbox isolation]' \
        '--manual[Prompt before every permissioned action]' \
        '(--help -h)--help[Print help]' \
        '(--help -h)-h[Print help]' \
        '(--version -V)--version[Print version]' \
        '(--version -V)-V[Print version]' \
        '1: :->cmds' \
        '*::arg:->args' \
        && ret=0

    case "$state" in
        cmds)
            local -a _cmds
            _cmds=(
                'run:Run one task headlessly'
                'exec:Run one task headlessly'
                'e:Run one task headlessly'
                'review:Run a non-interactive code review against uncommitted changes, a branch, or a commit'
                'resume:Resume a previous interactive session'
                'fork:Fork a previous session and open it interactively'
                'apply:Apply the latest diff from a session to the working tree'
                'a:Apply the latest diff from a session to the working tree'
                'login:Authenticate with a provider or check login status'
                'logout:Remove stored provider credentials'
                'features:Inspect or toggle configuration feature flags'
                'archive:Archive a saved session by ID'
                'unarchive:Unarchive a saved session by ID'
                'delete:Delete a saved session by ID'
                'doctor:Diagnose local installation, config, credentials, sandbox, and storage health'
                'sandbox:Run a command inside Freedas'\''s OS sandbox'
                'completion:Generate shell completion scripts (bash, zsh, fish, powershell, elvish)'
                'hooks:Inspect or test lifecycle hooks (`hooks.json`)'
                'execpolicy:Evaluate prefix execution policy rules (`.rules`)'
                'attach:Stream live events from a running server'
                'pr:Check out a pull request and start'
                'session:Session management'
                'export:Export a session as JSON'
                'import:Import a session JSON file'
                'stats:Token and cost statistics'
                'sync:Preview or apply import of instruction/skill files'
                'agent:Agent management'
                'skill:Skill registry'
                'mcp:MCP server management'
                'plugin:Plugins'
                'models:List models'
                'providers:Provider credentials'
                'workspace:Workspace selection'
                'web:Start the local web interface'
                'serve:Start the headless server'
                'acp:Agent Client Protocol server over stdio'
                'relay:Remote control relay'
                'router:Router diagnostics'
                'memory:Memory management'
                'rules:Print instructions for external coding agents invoking freedas'
                'bench:Benchmark harness'
                'debug:Print data/config/state paths, config layers, or prompt preview'
                'upgrade:Upgrade to the latest version'
                'uninstall:Uninstall'
                'help:Print this message or the help of the given subcommand(s)'
            )
            _describe -t commands 'subcommands' _cmds && ret=0
            ;;
        args)
            case "$line[1]" in
                'run'|'exec'|'e') _freedas_cmd_1 && ret=0 ;;
                'review') _freedas_cmd_10 && ret=0 ;;
                'resume') _freedas_cmd_11 && ret=0 ;;
                'fork') _freedas_cmd_12 && ret=0 ;;
                'apply'|'a') _freedas_cmd_13 && ret=0 ;;
                'login') _freedas_cmd_14 && ret=0 ;;
                'logout') _freedas_cmd_19 && ret=0 ;;
                'features') _freedas_cmd_20 && ret=0 ;;
                'archive') _freedas_cmd_29 && ret=0 ;;
                'unarchive') _freedas_cmd_30 && ret=0 ;;
                'delete') _freedas_cmd_31 && ret=0 ;;
                'doctor') _freedas_cmd_32 && ret=0 ;;
                'sandbox') _freedas_cmd_33 && ret=0 ;;
                'completion') _freedas_cmd_34 && ret=0 ;;
                'hooks') _freedas_cmd_35 && ret=0 ;;
                'execpolicy') _freedas_cmd_36 && ret=0 ;;
                'attach') _freedas_cmd_41 && ret=0 ;;
                'pr') _freedas_cmd_42 && ret=0 ;;
                'session') _freedas_cmd_43 && ret=0 ;;
                'export') _freedas_cmd_58 && ret=0 ;;
                'import') _freedas_cmd_59 && ret=0 ;;
                'stats') _freedas_cmd_60 && ret=0 ;;
                'sync') _freedas_cmd_61 && ret=0 ;;
                'agent') _freedas_cmd_62 && ret=0 ;;
                'skill') _freedas_cmd_69 && ret=0 ;;
                'mcp') _freedas_cmd_80 && ret=0 ;;
                'plugin') _freedas_cmd_97 && ret=0 ;;
                'models') _freedas_cmd_106 && ret=0 ;;
                'providers') _freedas_cmd_107 && ret=0 ;;
                'workspace') _freedas_cmd_116 && ret=0 ;;
                'web') _freedas_cmd_123 && ret=0 ;;
                'serve') _freedas_cmd_124 && ret=0 ;;
                'acp') _freedas_cmd_125 && ret=0 ;;
                'relay') _freedas_cmd_126 && ret=0 ;;
                'router') _freedas_cmd_139 && ret=0 ;;
                'memory') _freedas_cmd_146 && ret=0 ;;
                'rules') _freedas_cmd_157 && ret=0 ;;
                'bench') _freedas_cmd_158 && ret=0 ;;
                'debug') _freedas_cmd_163 && ret=0 ;;
                'upgrade') _freedas_cmd_164 && ret=0 ;;
                'uninstall') _freedas_cmd_165 && ret=0 ;;
                'help') _freedas_cmd_166 && ret=0 ;;
            esac
            ;;
    esac
    return ret
}

if (( ${+compstate} )) || [[ "${funcstack[1]:-}" == '_freedas' ]]; then
    _freedas "$@"
elif (( ${+functions[compdef]} )); then
    compdef _freedas 'freedas'
fi
