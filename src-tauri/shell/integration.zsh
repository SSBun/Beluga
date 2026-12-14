# 在 Beluga 子 Shell 中加载用户配置，并保留用户选择的 ZDOTDIR。
export ZDOTDIR="$BELUGA_USER_ZDOTDIR"
[[ -r "$BELUGA_USER_ZDOTDIR/.zshrc" ]] && source "$BELUGA_USER_ZDOTDIR/.zshrc"
export BELUGA_USER_ZDOTDIR="${ZDOTDIR:-$HOME}"
export ZDOTDIR="$BELUGA_INTEGRATION_ZDOTDIR"
autoload -Uz add-zsh-hook add-zle-hook-widget
function _beluga_detach() {
  add-zsh-hook -d preexec _beluga_preexec
  add-zsh-hook -d precmd _beluga_precmd
  add-zle-hook-widget -d line-init _beluga_line_init
  export ZDOTDIR="$BELUGA_USER_ZDOTDIR"
  unset BELUGA_BIN BELUGA_SESSION_ID BELUGA_INTEGRATION_ZDOTDIR BELUGA_ORIGINAL_ZDOTDIR BELUGA_USER_ZDOTDIR
  # Keep BELUGA_ACTIVE while the transparent PTY bridge remains, so nested shells
  # cannot silently reconnect it after the application has quit.
  unfunction _beluga_preexec _beluga_precmd _beluga_line_init _beluga_detach
  return 0
}
function _beluga_preexec() { printf '\033]697;PreExec\007' }
function _beluga_precmd() {
  local result=$?
  if ! alias | "$BELUGA_BIN" --context "$result" 2>/dev/null; then
    _beluga_detach
    return 0
  fi
  printf '\033]697;Dir=%s\007' "$PWD"
  printf '\033]697;ShellPath=/bin/zsh\007\033]697;Shell=zsh\007'
  # Report the plugin's style without changing how ZLE draws the suggestion.
  local style=${ZSH_AUTOSUGGEST_HIGHLIGHT_STYLE-}
  [[ $style != *[^a-zA-Z0-9,#=_-]* ]] || style=''
  printf '\033]697;ZshAutosuggestionColor=%s\007' "$style"
}
function _beluga_line_init() { printf '\033]697;NewCmd=%s\007' "$BELUGA_SESSION_ID" }
add-zsh-hook preexec _beluga_preexec
add-zsh-hook precmd _beluga_precmd
add-zle-hook-widget line-init _beluga_line_init
source "$BELUGA_INTEGRATION_ZDOTDIR/snippets.zsh"
