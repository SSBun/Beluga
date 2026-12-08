# 在 Fig-Verge 子 Shell 中加载用户配置，并保留用户选择的 ZDOTDIR。
export ZDOTDIR="$FIG_VERGE_USER_ZDOTDIR"
[[ -r "$FIG_VERGE_USER_ZDOTDIR/.zshrc" ]] && source "$FIG_VERGE_USER_ZDOTDIR/.zshrc"
export FIG_VERGE_USER_ZDOTDIR="${ZDOTDIR:-$HOME}"
export ZDOTDIR="$FIG_VERGE_INTEGRATION_ZDOTDIR"
autoload -Uz add-zsh-hook add-zle-hook-widget
function _fig_verge_preexec() { printf '\033]697;PreExec\007' }
function _fig_verge_precmd() {
  local result=$?
  alias | "$FIG_VERGE_BIN" --context "$result" 2>/dev/null
  printf '\033]697;Dir=%s\007' "$PWD"
  printf '\033]697;ShellPath=/bin/zsh\007\033]697;Shell=zsh\007'
}
function _fig_verge_line_init() { printf '\033]697;NewCmd=%s\007' "$FIG_VERGE_SESSION_ID" }
add-zsh-hook preexec _fig_verge_preexec
add-zsh-hook precmd _fig_verge_precmd
add-zle-hook-widget line-init _fig_verge_line_init
