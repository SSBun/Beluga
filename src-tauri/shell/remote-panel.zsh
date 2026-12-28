# ZLE owns editing. Static grammar uses one asynchronous, session-only stream.
typeset -gA _bg_cache=()
typeset -gi _bg_fd=-1 _bg_seq=0
typeset -g _bg_pending='' _bg_partial='' _bg_dismissed=''
function _bg_disconnect() {
  if (( _bg_fd >= 0 )); then
    zle -F $_bg_fd 2>/dev/null
    exec {_bg_fd}>&-
  fi
  _bg_fd=-1
  _bg_pending=''
  _bg_cache=()
  _bg_finish
}
function _bg_receive() {
  emulate -L zsh
  local chunk
  if [[ -n ${2-} ]] || ! sysread -i $_bg_fd -s 65536 chunk 2>/dev/null; then
    _bg_disconnect
    return 0
  fi
  _bg_partial+=$chunk
  if (( ${#_bg_partial} > 49152 )); then _bg_disconnect; return 0; fi
  [[ $_bg_partial == *$'\n' ]] || return 0
  if [[ $_bg_pending != '-' && -n $_bg_pending && ${_bg_partial%%|*} == $_bg_seq ]]; then
    _bg_cache[$_bg_pending]=${${_bg_partial#*|}%$'\n'}
  fi
  _bg_pending='' _bg_partial=''
  [[ $BUFFER != $_bg_dismissed ]] || return 0
  _bg_line=''
  _bg_refresh
}
# Walk the grammar one level at a time, including on paste. Do not send
# unfinished words, arbitrary argument values, paths or the edit buffer.
function _bg_resolve() {
  emulate -L zsh
  local -a words fields
  words=( ${(s: :)${BUFFER% *}} )
  local key=$words[1] word entry
  [[ -n $key && $key != *[^a-zA-Z0-9_.+-]* && ${#key} -le 90 && $#words -le 32 ]] || return 1
  shift words
  while true; do
    entry=${_bg_cache[$key]-}
    if [[ -z $entry ]]; then
      if (( _bg_fd >= 0 )) && [[ -z $_bg_pending ]]; then
        _bg_pending=$key
        (( ++_bg_seq ))
        syswrite -o $_bg_fd "$_bg_seq|$key"$'\n' 2>/dev/null || _bg_disconnect
      fi
      return 1
    fi
    fields=( "${(@s:|:)entry}" )
    _bg_kind=$fields[1]
    source_type=$fields[2]
    list=( "${(@)fields[3,-1]}" )
    (( $#words )) || return 0
    word=$words[1]
    shift words
    if [[ $word != */* && $word != *'~'* ]] && (( ${list[(Ie)$word]} )); then
      key+=" $word"
    else
      key+=' _'
    fi
  done
}
autoload -Uz add-zle-hook-widget
typeset -ga _bg_choices=()
typeset -gi _bg_index=1
typeset -g _bg_line='' _bg_token='' _bg_kind='' _bg_sent=''

function _bg_draw() {
  emulate -L zsh
  local frame=0
  if (( $#_bg_choices )); then
    frame="$_bg_index|$_bg_kind|${(j:|:)_bg_choices}"
  fi
  if [[ $frame != $_bg_sent ]]; then
    if [[ ${_bg_transport-} == stream ]]; then
      if (( _bg_fd >= 0 )); then
        syswrite -o $_bg_fd "panel|$frame"$'\n' 2>/dev/null || _bg_disconnect
      fi
    else
      print -rn -- $'\e]697;RemotePanel='"$frame"$'\a'
    fi
    _bg_sent=$frame
  fi
  return 0
}
function _bg_finish() {
  _bg_choices=()
  # Drain a late response before issuing another request on the stream.
  [[ -z $_bg_pending ]] || _bg_pending='-'
  _bg_dismissed=''
  _bg_cache=()
  _bg_line=''
  _bg_draw
}
function _bg_refresh() {
  emulate -L zsh
  setopt extendedglob
  if [[ ${_bg_transport-} == stream && $_bg_fd == -1 ]]; then
    _bg_choices=()
    return 0
  fi
  if [[ -n $RBUFFER || $KEYMAP == vicmd || $CONTEXT != start || $BUFFER == *[^a-zA-Z0-9_./~:@+\ -]* || ${#BUFFER} -gt 256 ]]; then
    _bg_finish
    return 0
  fi
  [[ $BUFFER != $_bg_line ]] || return 0
  _bg_dismissed=''
  _bg_line=$BUFFER
  _bg_choices=()
  _bg_index=1
  _bg_token=${BUFFER##* }
  local token=$_bg_token item prefix='' base='' name source_type=none
  local -a list
  _bg_kind=command
  if [[ -n $BUFFER && $BUFFER != *' '* && $token != *[^a-zA-Z0-9_.+-]* ]]; then
    list=( ${(ok)builtins[(I)${token}*]} ${(ok)commands[(I)${token}*]} )
  elif [[ $BUFFER == *' '* ]] && _bg_resolve; then
    if [[ ( $source_type == files || $source_type == folders ) && $token != -* && ( $token != *'~'* || $token == '~/'* ) ]]; then
      prefix=${token%${token##*/}}
      base=${prefix/#\~\//$HOME/}
      _bg_kind=path
      if [[ $source_type == folders ]]; then
        list=( "${base}${token##*/}"*(N-/Y12) )
      else
        list=( "${base}${token##*/}"*(NY12) )
      fi
    fi
  else
    list=()
  fi
  local -A seen
  for item in $list; do
    if [[ $_bg_kind == path ]]; then
      name=${item:t}
      [[ $name != -* && $name != *[^a-zA-Z0-9_.@+\ -]* ]] || continue
      [[ ! -d $item ]] || name+=/
      item=$prefix$name
    fi
    [[ $item == "$token"* && $item != "$token" && $item != *[^a-zA-Z0-9_./~:@+\ -]* && ${#item} -le 90 ]] || continue
    [[ -z ${seen[$item]-} ]] || continue
    seen[$item]=1
    _bg_choices+=("$item")
    (( $#_bg_choices < 7 )) || break
  done
  _bg_draw
}
function _bg_key() {
  emulate -L zsh
  local fallback=${_bg_original[$WIDGET]} value
  if [[ ( $WIDGET == bg-close || $WIDGET == bg-escape ) && ( ( -n $_bg_pending && $_bg_pending != '-' && $BUFFER != $_bg_dismissed ) || $#_bg_choices -gt 0 ) ]]; then
    _bg_dismissed=$BUFFER
    _bg_choices=()
    _bg_draw
    return 0
  fi
  if (( ! $#_bg_choices )) || [[ $CONTEXT != start || $BUFFER != $_bg_line || -n $RBUFFER ]]; then
    zle "$fallback"
    return
  fi
  case $WIDGET in
    bg-next) (( _bg_index = _bg_index % $#_bg_choices + 1 )) ;;
    bg-prev) (( _bg_index = (_bg_index + $#_bg_choices - 2) % $#_bg_choices + 1 )) ;;
    bg-accept)
      value=$_bg_choices[$_bg_index]
      LBUFFER=${LBUFFER%"$_bg_token"}${value// /\\ }
      [[ $value == */ ]] || LBUFFER+=' '
      _bg_choices=() ;;
  esac
  _bg_draw
}
typeset -gA _bg_original
function _bg_bind() {
  local binding=$(bindkey "$1")
  [[ ${binding##* } == $3 ]] || return 0
  _bg_original[$2]=${binding##* }
  zle -N "$2" _bg_key
  bindkey "$1" "$2"
}
_bg_bind '^I' bg-accept complete-word
_bg_bind '^N' bg-next down-line-or-history
_bg_bind '^P' bg-prev up-line-or-history
_bg_bind '^G' bg-close send-break
# Keep custom widgets and let ZLE resolve longer Escape sequences first.
_bg_bind '^[' bg-escape undefined-key
_bg_bind '^[' bg-escape vi-cmd-mode
if [[ ${_bg_socket-} == /tmp/beluga-????????????????????????????????.sock && -S $_bg_socket ]] && zmodload zsh/net/socket zsh/system 2>/dev/null && zsocket "$_bg_socket" 2>/dev/null; then
  _bg_fd=$REPLY
  command rm -f -- "$_bg_socket"
  zle -N _bg_receive
  zle -F -w $_bg_fd _bg_receive
  syswrite -o $_bg_fd "$_bg_secret"$'\n' 2>/dev/null || _bg_disconnect
fi
unset _bg_secret _bg_socket
add-zle-hook-widget line-pre-redraw _bg_refresh
add-zle-hook-widget line-finish _bg_finish
