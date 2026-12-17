# Fields live only in the active ZLE line. The payload is data, never shell code.
typeset -ga _beluga_pos _beluga_len _beluga_order
typeset -gi _beluga_field=0 _beluga_final=0 _beluga_final_order=0 _beluga_selected=0
typeset -g _beluga_original_map _beluga_before _beluga_after _beluga_default

function _beluga_fields_end() {
  emulate -L zsh
  (( _beluga_field )) || return 0
  _beluga_field=0
  REGION_ACTIVE=0
  [[ $KEYMAP == beluga-fields ]] && zle -K "$_beluga_original_map"
  : >| "$BELUGA_INTEGRATION_ZDOTDIR/snippet-active"
  _beluga_before='' _beluga_after='' _beluga_default=''
}

function _beluga_fields_select() {
  emulate -L zsh
  local -i i=$_beluga_field start=${_beluga_pos[$_beluga_field]} count=${_beluga_len[$_beluga_field]}
  _beluga_before=${BUFFER:0:$start}
  _beluga_after=${BUFFER:$((start+count))}
  _beluga_default=${BUFFER:$start:$count}
  CURSOR=$start
  MARK=$((start+count))
  _beluga_selected=$((count>0))
  REGION_ACTIVE=$_beluga_selected
}

function _beluga_fields_sync() {
  emulate -L zsh
  (( _beluga_field )) || return 0
  local -i i=$_beluga_field start=${#_beluga_before} count=$((${#BUFFER}-${#_beluga_before}-${#_beluga_after}))
  if [[ $KEYMAP != beluga-fields || $BUFFER != "$_beluga_before"*"$_beluga_after" ]] || ((count<0 || CURSOR<start || CURSOR>start+count)); then
    _beluga_fields_end
    return 0
  fi
  # A single redraw can contain multiple typed characters or a paste.
  if (( _beluga_selected )); then
    if (( count > _beluga_len[i] && CURSOR == start+count-_beluga_len[i] )) && [[ $RBUFFER == "$_beluga_default$_beluga_after" ]]; then
      RBUFFER=$_beluga_after
      (( count -= _beluga_len[i] ))
    fi
    if (( CURSOR!=start || count!=_beluga_len[i] )); then
      _beluga_selected=0 REGION_ACTIVE=0
    fi
  fi
  local -i delta=$((count-_beluga_len[i])) j
  if (( delta )); then
    for ((j=1; j<=${#_beluga_pos}; ++j)); do
      (( _beluga_order[j] > _beluga_order[i] )) && (( _beluga_pos[j]+=delta ))
    done
    (( _beluga_final_order > _beluga_order[i] )) && (( _beluga_final+=delta ))
    _beluga_len[i]=$count
  fi
  return 0
}

function _beluga_field_move() {
  emulate -L zsh
  _beluga_fields_sync
  (( _beluga_field )) || return 0
  if [[ $WIDGET == beluga-previous-field ]]; then
    (( _beluga_field > 1 )) && (( --_beluga_field ))
  elif (( _beluga_field == ${#_beluga_pos} )); then
    CURSOR=$_beluga_final
    _beluga_fields_end
    return 0
  else
    (( ++_beluga_field ))
  fi
  _beluga_fields_select
}

function _beluga_field_delete() {
  emulate -L zsh
  if (( _beluga_selected )); then
    RBUFFER=$_beluga_after
    REGION_ACTIVE=0 _beluga_selected=0
    _beluga_fields_sync
  else
    zle .backward-delete-char
  fi
}

function _beluga_insert_snippet() {
  emulate -L zsh
  local payload="$BELUGA_INTEGRATION_ZDOTDIR/snippet-input" expected position
  [[ -f $payload ]] || return 0
  {
    IFS= read -r position && IFS= read -r expected || return 1
    if [[ $position == <-> && $BUFFER == "$expected" && $CURSOR == $position ]]; then
      _beluga_apply_fields
    fi
  } < "$payload"
  : >| "$payload"
}

function _beluga_apply_fields() {
  emulate -L zsh
  local text final ordering pos len seq
  _beluga_pos=() _beluga_len=() _beluga_order=()
  {
    IFS= read -r text || return 1
    read -r final ordering || return 1
    [[ $final == <-> && $ordering == <-> ]] || return 1
    while read -r pos len seq; do
      [[ -n $pos ]] || break
      [[ $pos == <-> && $len == <-> && $seq == <-> ]] || return 1
      _beluga_pos+=($pos) _beluga_len+=($len) _beluga_order+=($seq)
    done
  }
  REGION_ACTIVE=0
  BUFFER=$text
  CURSOR=$final
  (( ${#_beluga_pos} )) || return 0
  _beluga_final=$final _beluga_final_order=$ordering
  _beluga_original_map=$KEYMAP
  bindkey -N beluga-fields "$KEYMAP" || return 1
  bindkey -M beluga-fields '^I' beluga-next-field
  bindkey -M beluga-fields '^[[Z' beluga-previous-field
  bindkey -M beluga-fields '^?' beluga-field-delete
  bindkey -M beluga-fields '^H' beluga-field-delete
  zle -K beluga-fields || return 1
  _beluga_field=1
  print -r -- 1 >| "$BELUGA_INTEGRATION_ZDOTDIR/snippet-active"
  _beluga_fields_select
}

zle -N beluga-insert-snippet _beluga_insert_snippet
zle -N beluga-next-field _beluga_field_move
zle -N beluga-previous-field _beluga_field_move
zle -N beluga-field-delete _beluga_field_delete
bindkey -M main '^[[697;42~' beluga-insert-snippet
add-zle-hook-widget line-pre-redraw _beluga_fields_sync
add-zle-hook-widget line-finish _beluga_fields_end
