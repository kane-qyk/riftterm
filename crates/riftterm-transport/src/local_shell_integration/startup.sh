# Executed as a command argument, never sent to the terminal's stdin.
riftterm_dir=$1
riftterm_namespace=$2
riftterm_shell=$3
shift 3
if [ -z "$riftterm_shell" ]; then
    riftterm_shell=$(getent passwd "$(id -u)" 2>/dev/null | cut -d: -f7)
    [ -n "$riftterm_shell" ] || riftterm_shell=${SHELL:-/bin/sh}
    set -- -l -i
fi
case "${riftterm_shell##*/}" in
    bash|bash.exe|zsh|zsh.exe|fish|fish.exe) ;;
    *) exec "$riftterm_shell" "$@" ;;
esac

# Rust owns this directory and removes it after the PTY and processes close.
# WSL must resolve the host path in the selected distribution; no guest /tmp
# directory or EXIT trap is needed, including when startup blocks in an rc file.
case $riftterm_namespace in
    wsl) riftterm_dir=$(wslpath -u "$riftterm_dir") || exec "$riftterm_shell" "$@" ;;
    native)
        case $riftterm_dir in
            [a-zA-Z]:/*) riftterm_dir=$(cygpath -u "$riftterm_dir") || exec "$riftterm_shell" "$@" ;;
        esac
        ;;
esac
# The bootstrap observes the actual guest shell and user, including WSL defaults.
# Emission waits for installed command hooks; names are encoded only for framing.
riftterm_program_b64=$(printf '%s' "$riftterm_shell" | base64 | tr -d '\r\n')
riftterm_user=$(id -un)
riftterm_user_b64=$(printf '%s' "$riftterm_user" | base64 | tr -d '\r\n')
RIFTTERM_LOCAL_IDENTITY=$riftterm_program_b64:$riftterm_user_b64
export RIFTTERM_LOCAL_IDENTITY
RIFTTERM_LOCAL_DIR=$riftterm_dir
export RIFTTERM_LOCAL_DIR

cat > "$riftterm_dir/bash" <<'RIFTTERM_BASH_EOF' || exec "$riftterm_shell" "$@"
# Remove only our loader, preserving string and array PROMPT_COMMAND hooks.
if [[ $(declare -p PROMPT_COMMAND 2>/dev/null) =~ ^declare\ -[^[:space:]]*r ]]; then
    unset RIFTTERM_LOCAL_DIR
    return 0
fi
__riftterm_loader='if [ -n "${RIFTTERM_LOCAL_DIR:-}" ]; then . "$RIFTTERM_LOCAL_DIR/bash"; fi'
for __riftterm_index in "${!PROMPT_COMMAND[@]}"; do
    PROMPT_COMMAND[$__riftterm_index]=${PROMPT_COMMAND[$__riftterm_index]//"$__riftterm_loader"/:}
done
unset __riftterm_loader __riftterm_index
__RIFTTERM_BASH_FULL__
__riftterm_install_prompt full || true
__riftterm_local_cwd() {
    local ret=$?
    if [ -n "${RIFTTERM_BASH_HOOKS_READY:-}" ] && [ -n "${RIFTTERM_LOCAL_IDENTITY:-}" ]; then
        printf '\033]7777;RiftTermShell:%s\007' "$RIFTTERM_LOCAL_IDENTITY"
        unset RIFTTERM_LOCAL_IDENTITY
    fi
    local path=$PWD
    # MSYS mounts such as /tmp need not be drive-letter aliases. Emit the
    # actual Windows URI rather than guessing their host mapping.
    case $OSTYPE in
        msys*|cygwin*) path=$(pwd -W 2>/dev/null) || path=$(cygpath -m "$PWD" 2>/dev/null) || path=$PWD ;;
    esac
    case $path in
        [a-zA-Z]:/*) path=/$path ;;
    esac
    printf '\033]7;file://localhost%s\007' "${path//%/%25}"
    return "$ret"
}
if [[ $(declare -p PROMPT_COMMAND 2>/dev/null) == 'declare -a '* ]]; then
    PROMPT_COMMAND+=(__riftterm_local_cwd)
else
    PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND
}__riftterm_local_cwd"
fi
export -n PROMPT_COMMAND
# The loader already runs at the first prompt, after the user's rc file.
# Complete SSH's deferred installer here so the first submitted command is observed.
if [ -n "${RIFTTERM_BASH_INSTALL_PENDING:-}" ]; then
    eval "${__rift_bp_install_payload-:}"
fi
unset RIFTTERM_LOCAL_DIR
__riftterm_local_cwd
if [ -n "${RIFTTERM_BASH_HOOKS_READY:-}" ]; then __rift_bp_interactive_mode; fi
RIFTTERM_BASH_EOF

cat > "$riftterm_dir/fish" <<'RIFTTERM_FISH_EOF' || exec "$riftterm_shell" "$@"
__RIFTTERM_FISH_FULL__
function __riftterm_local_cwd --on-event fish_prompt
    if set -q RIFTTERM_FISH_HOOKS_READY; and set -q RIFTTERM_LOCAL_IDENTITY
        printf '\033]7777;RiftTermShell:%s\007' "$RIFTTERM_LOCAL_IDENTITY"
        set -e RIFTTERM_LOCAL_IDENTITY
    end
    printf '\033]7;file://localhost%s\007' (string replace -a -- '%' '%25' $PWD)
end
__riftterm_install_prompt full
set -e RIFTTERM_LOCAL_DIR
RIFTTERM_FISH_EOF

cat > "$riftterm_dir/.zshenv" <<'RIFTTERM_ZSHENV_EOF' || exec "$riftterm_shell" "$@"
if [[ $RIFTTERM_LOCAL_USER_ZDOTDIR_SET = x ]]; then
    ZDOTDIR=$RIFTTERM_LOCAL_USER_ZDOTDIR
else
    unset ZDOTDIR
fi
[[ ! -r "${ZDOTDIR:-$HOME}/.zshenv" ]] || source "${ZDOTDIR:-$HOME}/.zshenv"
RIFTTERM_LOCAL_USER_ZDOTDIR=${ZDOTDIR:-$HOME}
RIFTTERM_LOCAL_USER_ZDOTDIR_SET=${ZDOTDIR+x}
if [[ -o rcs ]]; then
    ZDOTDIR=$RIFTTERM_LOCAL_DIR
else
    unset RIFTTERM_LOCAL_DIR RIFTTERM_LOCAL_USER_ZDOTDIR RIFTTERM_LOCAL_USER_ZDOTDIR_SET
fi
RIFTTERM_ZSHENV_EOF

cat > "$riftterm_dir/.zprofile" <<'RIFTTERM_ZPROFILE_EOF' || exec "$riftterm_shell" "$@"
if [[ $RIFTTERM_LOCAL_USER_ZDOTDIR_SET = x ]]; then
    ZDOTDIR=$RIFTTERM_LOCAL_USER_ZDOTDIR
else
    unset ZDOTDIR
fi
[[ ! -r "${ZDOTDIR:-$HOME}/.zprofile" ]] || source "${ZDOTDIR:-$HOME}/.zprofile"
RIFTTERM_LOCAL_USER_ZDOTDIR=${ZDOTDIR:-$HOME}
RIFTTERM_LOCAL_USER_ZDOTDIR_SET=${ZDOTDIR+x}
if [[ -o rcs ]]; then
    ZDOTDIR=$RIFTTERM_LOCAL_DIR
else
    unset RIFTTERM_LOCAL_DIR RIFTTERM_LOCAL_USER_ZDOTDIR RIFTTERM_LOCAL_USER_ZDOTDIR_SET
fi
RIFTTERM_ZPROFILE_EOF

cat > "$riftterm_dir/.zshrc" <<'RIFTTERM_ZSHRC_EOF' || exec "$riftterm_shell" "$@"
if [[ $RIFTTERM_LOCAL_USER_ZDOTDIR_SET = x ]]; then
    ZDOTDIR=$RIFTTERM_LOCAL_USER_ZDOTDIR
else
    unset ZDOTDIR
fi
if [[ -n $RIFTTERM_LOCAL_DIR && $HISTFILE == "$RIFTTERM_LOCAL_DIR/.zsh_history" ]]; then
    HISTFILE=${ZDOTDIR:-$HOME}/.zsh_history
fi
[[ ! -r "${ZDOTDIR:-$HOME}/.zshrc" ]] || source "${ZDOTDIR:-$HOME}/.zshrc"
__RIFTTERM_ZSH_FULL__
__riftterm_install_prompt full || true
__riftterm_local_cwd() {
    if [[ -n ${RIFTTERM_ZSH_HOOKS_READY:-} && -n ${RIFTTERM_LOCAL_IDENTITY:-} ]]; then
        printf '\033]7777;RiftTermShell:%s\007' "$RIFTTERM_LOCAL_IDENTITY"
        unset RIFTTERM_LOCAL_IDENTITY
    fi
    printf '\033]7;file://localhost%s\007' "${PWD//%/%25}"
}
autoload -Uz add-zsh-hook
add-zsh-hook precmd __riftterm_local_cwd
if [[ -o login && -o rcs ]]; then
    RIFTTERM_LOCAL_USER_ZDOTDIR=${ZDOTDIR:-$HOME}
    RIFTTERM_LOCAL_USER_ZDOTDIR_SET=${ZDOTDIR+x}
    ZDOTDIR=$RIFTTERM_LOCAL_DIR
else
    unset RIFTTERM_LOCAL_DIR RIFTTERM_LOCAL_USER_ZDOTDIR RIFTTERM_LOCAL_USER_ZDOTDIR_SET
fi
RIFTTERM_ZSHRC_EOF

cat > "$riftterm_dir/.zlogin" <<'RIFTTERM_ZLOGIN_EOF' || exec "$riftterm_shell" "$@"
if [[ $RIFTTERM_LOCAL_USER_ZDOTDIR_SET = x ]]; then
    ZDOTDIR=$RIFTTERM_LOCAL_USER_ZDOTDIR
else
    unset ZDOTDIR
fi
[[ ! -r "${ZDOTDIR:-$HOME}/.zlogin" ]] || source "${ZDOTDIR:-$HOME}/.zlogin"
unset RIFTTERM_LOCAL_DIR RIFTTERM_LOCAL_USER_ZDOTDIR RIFTTERM_LOCAL_USER_ZDOTDIR_SET
RIFTTERM_ZLOGIN_EOF

case "${riftterm_shell##*/}" in
    bash|bash.exe)
        # Profiles retain control: if they replace PROMPT_COMMAND, integration
        # is skipped rather than overriding user startup behavior.
        PROMPT_COMMAND='if [ -n "${RIFTTERM_LOCAL_DIR:-}" ]; then . "$RIFTTERM_LOCAL_DIR/bash"; fi'${PROMPT_COMMAND:+"; $PROMPT_COMMAND"}
        export PROMPT_COMMAND
        exec "$riftterm_shell" "$@"
        ;;
    zsh|zsh.exe)
        RIFTTERM_LOCAL_USER_ZDOTDIR=${ZDOTDIR:-$HOME}
        RIFTTERM_LOCAL_USER_ZDOTDIR_SET=${ZDOTDIR+x}
        ZDOTDIR=$riftterm_dir
        export RIFTTERM_LOCAL_USER_ZDOTDIR RIFTTERM_LOCAL_USER_ZDOTDIR_SET ZDOTDIR
        exec "$riftterm_shell" "$@"
        ;;
    fish|fish.exe)
        exec "$riftterm_shell" --init-command 'source "$RIFTTERM_LOCAL_DIR/fish"' "$@"
        ;;
esac
