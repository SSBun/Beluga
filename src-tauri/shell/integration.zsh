# 在 Beluga 子 Shell 中加载用户配置，并保留用户选择的 ZDOTDIR。
export ZDOTDIR="$BELUGA_USER_ZDOTDIR"
[[ -r "$BELUGA_USER_ZDOTDIR/.zshrc" ]] && source "$BELUGA_USER_ZDOTDIR/.zshrc"
export BELUGA_USER_ZDOTDIR="${ZDOTDIR:-$HOME}"
export ZDOTDIR="$BELUGA_INTEGRATION_ZDOTDIR"
autoload -Uz add-zsh-hook add-zle-hook-widget
function _beluga_preexec() { printf '\033]697;PreExec\007' }
function _beluga_precmd() {
  local result=$?
  alias | "$BELUGA_BIN" --context "$result" 2>/dev/null
  printf '\033]697;Dir=%s\007' "$PWD"
  printf '\033]697;ShellPath=/bin/zsh\007\033]697;Shell=zsh\007'
}
function _beluga_line_init() { printf '\033]697;NewCmd=%s\007' "$BELUGA_SESSION_ID" }
add-zsh-hook preexec _beluga_preexec
add-zsh-hook precmd _beluga_precmd
add-zle-hook-widget line-init _beluga_line_init
