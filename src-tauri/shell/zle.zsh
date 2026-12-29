# 本地 ZLE 会话直接连接应用，外部程序不经过额外的 PTY。
zmodload zsh/net/socket zsh/system zsh/zselect zsh/zle zsh/datetime || return 1
typeset -gi _bz_enabled=1 _bz_fd=-1 _bz_rev=0 _bz_pos=-1 _bz_live=0 _bz_serial=0
typeset -g _bz_partial='' _bz_buffer='' _bz_keys='' _bz_context='' _bz_focused=0
typeset -gF _bz_expiry=0
typeset -gA _bz_original _bz_actions _bz_sequences
typeset -g _bz_hidden='' _bz_accept=''

# Adapter for zsh-autosuggestions. Its own widgets maintain the highlight
# and replace pending asynchronous requests without touching other regions.
_bz_plugin_hint() {
  [[ -n $POSTDISPLAY && ${_ZSH_AUTOSUGGEST_LAST_HIGHLIGHT-} == "$#BUFFER $(( $#BUFFER + $#POSTDISPLAY )) "* &&
     ${widgets[autosuggest-clear]-} == user:_zsh_autosuggest_widget_clear &&
     ${widgets[autosuggest-suggest]-} == user:_zsh_autosuggest_widget_suggest ]]
}
_bz_autosuggest() {
  [[ ${widgets[autosuggest-$1]-} == user:_zsh_autosuggest_widget_$1 ]] || return 1
  case $1 in
    clear) zle autosuggest-clear ;;
    suggest)
      (( ! ${+_ZSH_AUTOSUGGEST_DISABLED} )) || return 1
      zle autosuggest-suggest -- "$BUFFER$2" ;;
    fetch)
      [[ -n ${_ZSH_AUTOSUGGEST_ASYNC_FD-} ]] &&
        (( ${+ZSH_AUTOSUGGEST_USE_ASYNC} && ! ${+_ZSH_AUTOSUGGEST_DISABLED} )) || return 1
      zle autosuggest-fetch ;;
  esac
}
_bz_show_hint() {
  local saved=$_bz_hidden
  _bz_hidden=''
  [[ -n $saved && -z $POSTDISPLAY && $BUFFER == "$_bz_buffer" && $CURSOR == $_bz_pos ]] || return 0
  _bz_autosuggest suggest "$saved" || :
}
_bz_panel_active() {
  [[ $CONTEXT == start && $KEYMAP != vicmd && $KEYMAP != beluga-fields &&
     $BUFFER == "$_bz_buffer" && $CURSOR == $_bz_pos ]] &&
    (( _bz_live && _bz_focused && EPOCHREALTIME * 1000 < _bz_expiry ))
}
_bz_sync_hint() {
  if [[ -z $_bz_accept ]] || ! _bz_panel_active; then
    _bz_show_hint
  elif [[ -n $POSTDISPLAY ]]; then
    local hint=$POSTDISPLAY
    if _bz_plugin_hint && _bz_autosuggest clear; then
      _bz_hidden=$hint
    else
      _bz_hidden=''
    fi
  fi
  return 0
}
_bz_restore() {
  emulate -L zsh
  local widget binding seq
  for widget in ${(k)_bz_original}; do
    seq=${_bz_sequences[$widget]}
    binding=$(bindkey -M main -- "$seq") || continue
    [[ ${binding##* } == $widget ]] || continue
    bindkey -M main -- "$seq" "${_bz_original[$widget]}"
    zle -D "$widget"
  done
  _bz_original=() _bz_sequences=() _bz_actions=() _bz_keys='' _bz_accept=''
}

_bz_quote() {
  local text=$1
  text=${text//\\/\\\\}
  text=${text//\"/\\\"}
  text=${text//$'\n'/\\n}
  text=${text//$'\t'/\\t}
  [[ $text != *[[:cntrl:]]* ]] || return 1
  REPLY="\"$text\""
}
_bz_disconnect() {
  if (( _bz_fd >= 0 )); then
    zle -F $_bz_fd 2>/dev/null
    exec {_bz_fd}>&-
  fi
  _bz_show_hint
  _bz_fd=-1 _bz_expiry=0 _bz_partial='' _bz_focused=0 _bz_pos=-1
  _bz_restore
}
_bz_send() {
  emulate -L zsh
  (( _bz_fd >= 0 )) || return 1
  local LC_ALL=C written=0 frame="{\"sessionId\":\"$BELUGA_SESSION_ID\",\"kind\":\"$1\"${2:+,$2}}"$'\n'
  # Never wait for a busy broker on the editor path.
  if (( $#frame <= 8192 )) && zselect -t 0 -w $_bz_fd 2>/dev/null &&
      syswrite -o $_bz_fd -c written "$frame" 2>/dev/null && (( written == $#frame )); then
    return 0
  fi
  _bz_disconnect
  return 1
}
_bz_history() {
  emulate -L zsh
  local REPLY cmd
  [[ $1 != ' '* && $1 != *$'\n'* ]] || return 0
  _bz_quote "$1" || return 0
  cmd=$REPLY
  _bz_quote "$PWD" || return 0
  _bz_send history "\"command\":$cmd,\"started\":\"$2\",\"cwd\":$REPLY" || :
}
_bz_focus() {
  _bz_focused=$1
  _bz_expiry=0
  _bz_show_hint
  local focused=false
  [[ $1 == 1 ]] && focused=true
  _bz_send focus "\"focused\":$focused" || :
}
_bz_in() { _bz_focus 1 }
_bz_out() { _bz_focus 0 }
_bz_refresh() {
  emulate -L zsh
  (( _bz_live && _bz_fd >= 0 )) || return 0
  _bz_sync_hint
  if [[ $CONTEXT != start || $KEYMAP == vicmd || ${_beluga_field:-0} != 0 || $BUFFER == *$'\n'* || $#BUFFER -gt 1500 ]]; then
    if (( _bz_pos >= 0 )); then
      _bz_pos=-1 _bz_expiry=0
      _bz_send running || :
    fi
    return 0
  fi
  if (( _bz_pos >= 0 && (PENDING || KEYS_QUEUED_COUNT) )); then
    _bz_expiry=0
    return 0
  fi
  [[ $_bz_buffer != "$BUFFER" || $_bz_pos != $CURSOR ]] || return 0
  local REPLY typed=false
  if (( _bz_pos >= 0 )) && [[ $_bz_buffer != "$BUFFER" ]]; then
    typed=true
    (( _bz_focused )) || _bz_focus 1
  fi
  _bz_quote "$BUFFER" || { _bz_disconnect; return 0; }
  _bz_buffer=$BUFFER _bz_pos=$CURSOR _bz_expiry=0
  (( ++_bz_rev ))
  _bz_send buffer "\"buffer\":$REPLY,\"cursor\":$CURSOR,\"typedEcho\":$typed,\"snippetReady\":true,\"context\":{$_bz_context,\"zleRevision\":$_bz_rev}" || :
}
_bz_key() {
  emulate -L zsh
  local original=${_bz_original[$WIDGET]} code=0
  # ZLE waits KEYTIMEOUT for Escape prefixes before dispatching this widget.
  # Drain queued renewals without extending the lease or changing KEYTIMEOUT.
  if [[ $KEYS == $'\e' ]] && (( _bz_fd >= 0 && EPOCHREALTIME * 1000 >= _bz_expiry )) &&
      zselect -t 0 -r $_bz_fd 2>/dev/null; then
    _bz_receive
  fi
  local action=${_bz_actions[$WIDGET]-}
  [[ $KEYS == $'\t' ]] && code=48
  if [[ -n $action ]] && _bz_panel_active &&
    _bz_send key "\"action\":\"$action\",\"zleRevision\":$_bz_rev,\"zleKey\":${WIDGET##*-},\"keypress\":{\"appleKeyCode\":$code},\"context\":{$_bz_context}"; then
    return 0
  fi
  _bz_show_hint
  zle "$original" -w
}
_bz_standard_widget() {
  local name=$1 handler=${widgets[$1]-} version
  # zsh-autosuggestions wraps both builtins and compinit widgets. Follow only
  # its known standard targets. The original wrapper remains the fallback.
  if [[ $handler == user:_zsh_autosuggest_bound_<->_"$name" ]]; then
    version=${handler#user:_zsh_autosuggest_bound_}
    version=${version%%_*}
    handler=${widgets[${ZSH_AUTOSUGGEST_ORIGINAL_WIDGET_PREFIX:-autosuggest-orig-}${version}-${name}]-}
    [[ $handler == user:_zsh_autosuggest_orig_"$name" && ${widgets[.$name]-} == builtin ]] && return 0
  fi
  [[ $handler == builtin || $handler == "completion:.$name:_main_complete" ]]
}
_bz_bind() {
  emulate -L zsh
  local pair part seq oct char binding original widget
  _bz_actions=() _bz_accept=''
  for pair in ${(s: :)1}; do
    seq=''
    for part in ${(s:,:)${pair%%:*}}; do
      [[ $part == <1-127> ]] || continue 2
      printf -v oct '%03o' "$part"
      printf -v char '%b' "\\$oct"
      seq+=$char
    done
    [[ -n $seq ]] || continue
    binding=$(bindkey -M main -- "$seq") || continue
    original=${binding##* }
    if [[ $original == beluga-zle-key-<-> ]]; then
      widget=$original
    else
      [[ $binding != *' "'* && $original != self-insert ]] || continue
      _bz_standard_widget "$original" || continue
      widget=beluga-zle-key-$(( ++_bz_serial ))
      _bz_original[$widget]=$original
      _bz_sequences[$widget]=$seq
      zle -N "$widget" _bz_key
      bindkey -M main -- "$seq" "$widget"
    fi
    _bz_actions[$widget]=${pair#*:}
    [[ ${pair#*:} == insertSelected ]] && _bz_accept=$widget
  done
  return 0
}
# One widget for plain completions and snippets. Keep the wire payload out
# of the key queue and separate this edit from the preceding typed word.
_bz_apply_completion() {
  emulate -L zsh
  [[ $1 == $_bz_rev && $BUFFER == "$_bz_buffer" && $CURSOR == $_bz_pos &&
     $CONTEXT == start && $KEYMAP != vicmd && $KEYMAP != beluga-fields ]] &&
    (( _bz_live && _bz_focused && ! _beluga_field )) || return 1
  local before=$BUFFER suffix=$POSTDISPLAY newline=$'\n' plugin=0
  _bz_plugin_hint && plugin=1
  zle .split-undo
  _beluga_apply_fields <<< "${2//$'\x1e'/$newline}" || return 1
  if [[ $BUFFER != "$before" ]]; then
    _bz_hidden=''
    if (( plugin )); then
      _bz_autosuggest clear || :
    fi
    # Unmarked inline suggestions have no ownership API. Only consume a
    # suffix that was actually inserted at the end of the old command.
    if [[ -n $suffix && $POSTDISPLAY == "$suffix" && $_bz_pos == $#before &&
          ( $BUFFER == "$before$suffix" || $BUFFER == "$before$suffix " ) ]]; then
      POSTDISPLAY=''
    fi
    _bz_autosuggest fetch || :
  fi
  zle .split-undo
  return 0
}
zle -N _bz_apply_completion
_bz_record() {
  emulate -L zsh
  local kind=${1%%|*} rest=${1#*|} revision token payload original
  revision=${rest%%|*} rest=${rest#*|}
  token=${rest%%|*} payload=${rest#*|}
  [[ $revision == $_bz_rev && $BUFFER == "$_bz_buffer" && $CURSOR == $_bz_pos && $_bz_live == 1 ]] || return 0
  case $kind in
    keys)
      [[ $token == <-> ]] || return 0
      _bz_expiry=$token
      if [[ $_bz_keys != "$payload" ]]; then
        _bz_keys=$payload
        _bz_bind "$payload"
      fi
      _bz_sync_hint ;;
    edit)
      local before=$BUFFER
      zle _bz_apply_completion -w -- "$revision" "$payload" || return 0
      if [[ $token != - && $BUFFER != "$before" ]]; then
        _bz_send inserted "\"token\":\"$token\",\"chars\":$(( $#BUFFER > $#before ? $#BUFFER - $#before : 0 ))" || :
      fi
      _bz_refresh
      zle -R ;;
    pass)
      [[ $token == <-> && $_bz_focused == 1 ]] && (( EPOCHREALTIME * 1000 < _bz_expiry )) || return 0
      original=${_bz_original[beluga-zle-key-$token]-}
      _bz_show_hint
      [[ -z $original ]] || zle "$original" -w ;;
  esac
  return 0
}
_bz_receive() {
  emulate -L zsh
  local chunk record
  if [[ -n ${2-} ]] || ! sysread -i $_bz_fd -s 65536 chunk 2>/dev/null; then
    _bz_disconnect
    return 0
  fi
  _bz_partial+=$chunk
  while [[ $_bz_partial == *$'\n'* ]]; do
    record=${_bz_partial%%$'\n'*}
    _bz_partial=${_bz_partial#*$'\n'}
    _bz_record "$record"
  done
  (( $#_bz_partial < 65536 )) || _bz_disconnect
  return 0
}
_bz_init() {
  emulate -L zsh
  local REPLY
  if (( _bz_fd < 0 )); then
    zsocket "$HOME/Library/Application Support/Beluga/broker.sock" 2>/dev/null || return 0
    local raw=$REPLY
    # macOS zsocket descriptors survive exec. Keep only a close-on-exec copy.
    sysopen -rw -o cloexec -u _bz_fd /dev/fd/$raw 2>/dev/null || _bz_fd=-1
    exec {raw}>&-
    (( _bz_fd >= 0 )) || return 0
    zle -F -w $_bz_fd _bz_receive || { _bz_disconnect; return 0; }
  fi
  local terminal
  _bz_quote "${TERM_PROGRAM-}" || return 0
  terminal=$REPLY
  _bz_quote "$PWD" || return 0
  _bz_context="\"sessionId\":\"$BELUGA_SESSION_ID\",\"terminal\":$terminal,\"shellPath\":\"/bin/zsh\",\"processName\":\"zsh\",\"currentWorkingDirectory\":$REPLY"
  _bz_live=1 _bz_pos=-1 _bz_focused=0
  printf '\033[?1004h'
  _bz_refresh
}
_bz_finish() {
  _bz_hidden=''
  _bz_live=0 _bz_expiry=0 _bz_pos=-1 _bz_buffer=''
  printf '\033[?1004l'
  _bz_send running || :
  _bz_restore
}
_bz_cleanup() {
  emulate -L zsh
  setopt extendedglob
  _bz_disconnect
  local dir=$BELUGA_INTEGRATION_ZDOTDIR
  [[ $BELUGA_SESSION_ID == [0-9a-f]##-[0-9a-f]##-[0-9a-f]##-[0-9a-f]##-[0-9a-f]## && $dir == "$HOME/Library/Application Support/Beluga/sessions/$BELUGA_SESSION_ID" && ! -L $dir ]] || return 0
  /bin/rm -f -- "$dir"/{.zshenv,.zlogin,.zprofile,.zshrc,zle.zsh,snippets.zsh,history-start,snippet-active,snippet-input,history-active}
  /bin/rmdir "$dir" 2>/dev/null || :
}
zle -N _bz_receive
zle -N _bz_in
zle -N _bz_out
[[ $(bindkey '^[[I') == *' undefined-key' ]] && bindkey '^[[I' _bz_in
[[ $(bindkey '^[[O') == *' undefined-key' ]] && bindkey '^[[O' _bz_out
add-zle-hook-widget line-init _bz_init
add-zle-hook-widget line-pre-redraw _bz_refresh
add-zle-hook-widget line-finish _bz_finish
add-zsh-hook zshexit _bz_cleanup
