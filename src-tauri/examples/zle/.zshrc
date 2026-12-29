[[ -o interactive && ${BELUGA_ZLE_DIR-} == ${${(%):-%x}:A:h} && -n ${BELUGA_ZLE_NAMES-} ]] || return 0
if [[ -n $BELUGA_ZLE_PREVIOUS ]]; then
  export ZDOTDIR=$BELUGA_ZLE_PREVIOUS
else
  unset ZDOTDIR
fi

typeset -A _demo_names
for _demo_row in ${(f)BELUGA_ZLE_NAMES}; do
  _demo_names[${_demo_row%% *}]=${_demo_row#* }
done
unset _demo_row BELUGA_ZLE_NAMES BELUGA_ZLE_PREVIOUS BELUGA_ZLE_DIR
unset HISTFILE
PROMPT='ZLE %~ %# '

# 只匹配光标左侧的简单子命令，保留右侧已有参数。
_demo_suffix() {
  emulate -L zsh
  local pattern='^(git|npm|pnpm|cargo) +([a-z0-9][a-z0-9-]*)$'
  local -a match
  local name
  REPLY=''
  [[ $CONTEXT == start && ( -z $RBUFFER || $RBUFFER == ' '* ) ]] || return 0
  [[ $LBUFFER =~ $pattern ]] || return 0
  for name in ${=_demo_names[$match[1]]}; do
    if [[ $name == "$match[2]"* ]]; then
      REPLY=${name#"$match[2]"}
      break
    fi
  done
  return 0
}
_demo_preview() {
  local REPLY
  _demo_suffix
  if [[ -n $RBUFFER ]]; then
    POSTDISPLAY=''
    return 0
  fi
  POSTDISPLAY=$REPLY
  if [[ -n $REPLY ]]; then
    region_highlight+=("P $#BUFFER $(( $#BUFFER + $#REPLY )) fg=8 memo=beluga")
  fi
}
_demo_clear() {
  POSTDISPLAY=''
  region_highlight=( ${region_highlight:#*memo=beluga} )
}
_demo_accept() {
  local REPLY
  _demo_suffix
  LBUFFER+=$REPLY
  _demo_clear
}
zmodload zsh/zle || return 1
autoload -Uz add-zle-hook-widget
add-zle-hook-widget line-pre-redraw _demo_clear
add-zle-hook-widget line-pre-redraw _demo_preview
add-zle-hook-widget line-finish _demo_clear
zle -N beluga-demo-accept _demo_accept
bindkey '^X^A' beluga-demo-accept
