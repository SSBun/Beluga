# 在 Beluga 子 Shell 中加载用户配置，并保留用户选择的 ZDOTDIR。
export ZDOTDIR="$BELUGA_USER_ZDOTDIR"
if [[ ${BELUGA_ZLE_SESSION-} == "$BELUGA_SESSION_ID" && ${HISTFILE-} == "$BELUGA_INTEGRATION_ZDOTDIR/.zsh_history" ]]; then
  HISTFILE=$ZDOTDIR/.zsh_history
fi
[[ -r "$BELUGA_USER_ZDOTDIR/.zshrc" ]] && source "$BELUGA_USER_ZDOTDIR/.zshrc"
export BELUGA_USER_ZDOTDIR="${ZDOTDIR:-$HOME}"
export ZDOTDIR="$BELUGA_INTEGRATION_ZDOTDIR"
autoload -Uz add-zsh-hook add-zle-hook-widget
zmodload zsh/datetime 2>/dev/null || :
if [[ ${BELUGA_ZLE_SESSION-} == "$BELUGA_SESSION_ID" && -n $BELUGA_SESSION_ID ]]; then
  source "$BELUGA_INTEGRATION_ZDOTDIR/zle.zsh"
fi
function _beluga_preexec() {
  typeset -g _beluga_feedback=0
  if [[ -n ${_beluga_shown-} ]]; then
    if [[ $1 != "$_beluga_shown" ]]; then
      _beluga_feedback=-1
    elif [[ ${_beluga_accepted-} == 1 ]]; then
      _beluga_feedback=1
    fi
  fi
  unset _beluga_shown _beluga_accepted
  typeset -g _beluga_previous=${_beluga_last_start-}
  typeset -g _beluga_started=${EPOCHREALTIME-}
  typeset -g _beluga_last_start=$_beluga_started
  print -rn -- "$_beluga_started" >| "$BELUGA_INTEGRATION_ZDOTDIR/history-start"
  if (( ${_bz_enabled:-0} )); then
    _bz_history "$1" "$_beluga_started"
  else
    printf '\033]697;PreExec\007'
  fi
}
export BELUGA_SSH_LOCK=1
function _beluga_precmd() {
  local result=$? started=${_beluga_started-} elapsed=''
  # The local prompt is also the recovery point after SSH disconnects or is killed.
  (( ${_bz_enabled:-0} )) || printf '\033]697;OSCUnlock=%s\007' "$BELUGA_SESSION_ID"
  unset _beluga_started
  if [[ -n $started && -n ${EPOCHREALTIME-} ]]; then
    local -i milliseconds=$(( (EPOCHREALTIME - started) * 1000 ))
    elapsed=$milliseconds
  fi
  # Keep prompt markers available to the PTY while the broker is offline.
  unset _beluga_shown _beluga_accepted
  typeset -g _beluga_prediction=''
  if [[ -x $BELUGA_BIN ]]; then
    if [[ -n $started && -n ${_beluga_predict_key-} ]]; then
      _beluga_prediction=$(alias | "$BELUGA_BIN" --context "$result" "$started" "$elapsed" "${_beluga_previous-}" "${_beluga_feedback-0}" 2>/dev/null) || _beluga_prediction=''
    else
      alias | "$BELUGA_BIN" --context "$result" "$started" "$elapsed" 2>/dev/null || :
    fi
  fi
  (( ${_bz_enabled:-0} )) && return 0
  printf '\033]697;Dir=%s\007' "$PWD"
  printf '\033]697;ShellPath=/bin/zsh\007\033]697;Shell=zsh\007'
  # Report the plugin's style without changing how ZLE draws the suggestion.
  local style=${ZSH_AUTOSUGGEST_HIGHLIGHT_STYLE-}
  [[ $style != *[^a-zA-Z0-9,#=_-]* ]] || style=''
  printf '\033]697;ZshAutosuggestionColor=%s\007' "$style"
}
function _beluga_line_init() {
  (( ${_bz_enabled:-0} )) || printf '\033]697;NewCmd=%s\007' "$BELUGA_SESSION_ID"
  if [[ -z $BUFFER && -n ${_beluga_prediction-} ]]; then
    typeset -g _beluga_shown=$_beluga_prediction
    zle -M "$_beluga_predict_key  →  $_beluga_prediction"
  else
    _beluga_prediction=''
  fi
}
function _beluga_accept_prediction() {
  emulate -L zsh
  [[ -z $BUFFER && -n $_beluga_prediction && -n $_beluga_last_start ]] || return 0
  local candidate
  candidate=$("$BELUGA_BIN" --prediction "$_beluga_last_start" 2>/dev/null) || return 0
  if [[ $candidate == "$_beluga_prediction" && $candidate != *[[:cntrl:]]* ]]; then
    typeset -g _beluga_accepted=1
    BUFFER=$candidate
    CURSOR=${#BUFFER}
  fi
  _beluga_prediction=''
}
function _beluga_prediction_clear() {
  if [[ -n $BUFFER || $WIDGET == zle-line-finish ]]; then _beluga_prediction=''; fi
  return 0
}
# Only replace standard ZLE defaults. Keep plugin and user widgets intact.
function _beluga_bind_shortcut() {
  emulate -L zsh
  local key=$1 widget=$2 handler=$3 standard sequence="^$1"
  case $key in
    A) standard=beginning-of-line ;;
    B) standard=backward-char ;;
    E) standard=end-of-line ;;
    F) standard=forward-char ;;
    K) standard=kill-line ;;
    L) standard=clear-screen ;;
    N) standard=down-line-or-history ;;
    P) standard=up-line-or-history ;;
    U) standard=kill-whole-line ;;
    V) standard=quoted-insert ;;
    W) standard=backward-kill-word ;;
    Y) standard=yank ;;
    G) standard=send-break ;;
    R) standard=history-incremental-search-backward ;;
    O) standard=accept-line-and-down-history ;;
    T) standard=transpose-chars ;;
    X[a-z])
      [[ $(bindkey -M main '^X') == *' undefined-key' ]] || return 1
      case $key in
        Xg) standard=list-expand ;;
        Xr) standard=history-incremental-search-backward ;;
        Xs) standard=history-incremental-search-forward ;;
        Xu) standard=undo ;;
      esac ;;
    F[5-9]|F1[0-2])
      local -a codes=(15 17 18 19 20 21 23 24)
      sequence="^[[${codes[${key#F}-4]}~" ;;
    *) return 1 ;;
  esac
  local current=$(bindkey -M main "$sequence")
  [[ ${current##* } == undefined-key || ${current##* } == "$standard" ]] || return 1
  zle -N "$widget" "$handler" && bindkey -M main "$sequence" "$widget"
}
if _beluga_bind_shortcut "$BELUGA_PREDICTION_KEY" beluga-accept-prediction _beluga_accept_prediction; then
  typeset -g _beluga_predict_key="Ctrl+${BELUGA_PREDICTION_KEY/X/X }"
  [[ $BELUGA_PREDICTION_KEY == F?* ]] && _beluga_predict_key=$BELUGA_PREDICTION_KEY
  add-zle-hook-widget line-pre-redraw _beluga_prediction_clear
  add-zle-hook-widget line-finish _beluga_prediction_clear
fi
add-zsh-hook preexec _beluga_preexec
add-zsh-hook precmd _beluga_precmd
add-zle-hook-widget line-init _beluga_line_init
source "$BELUGA_INTEGRATION_ZDOTDIR/snippets.zsh"

function _beluga_history_search() {
  emulate -L zsh
  (( _beluga_field )) && return 0
  local choice mode=--history-search
  [[ $WIDGET == beluga-palette ]] && mode=--palette
  (( ${_bz_enabled:-0} )) && _bz_finish
  zle -I
  if choice=$("$BELUGA_BIN" "$mode") && [[ -n $choice ]]; then
    if [[ $mode == --palette && $choice == *$'\n'* ]]; then
      _beluga_apply_fields <<< "$choice"
    elif [[ $choice != *[[:cntrl:]]* ]]; then
      BUFFER=$choice
      CURSOR=${#BUFFER}
      REGION_ACTIVE=0
    fi
  fi
  # A killed picker cannot run its normal screen and session cleanup.
  if [[ -e $BELUGA_INTEGRATION_ZDOTDIR/history-active ]]; then
    /bin/rm -f -- "$BELUGA_INTEGRATION_ZDOTDIR/history-active"
    printf '\033[0m\033[?25h\033[?1049l' > /dev/tty
  fi
  (( ${_bz_enabled:-0} )) && _bz_init
  zle reset-prompt
}
_beluga_bind_shortcut "$BELUGA_PALETTE_KEY" beluga-palette _beluga_history_search || :
_beluga_bind_shortcut "$BELUGA_SEARCH_KEY" beluga-history-search _beluga_history_search || :
unfunction _beluga_bind_shortcut
