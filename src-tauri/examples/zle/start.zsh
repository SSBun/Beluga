#!/bin/zsh -f
# 只启动独立交互 Shell，不在调用者中安装任何 Hook。
[[ $ZSH_EVAL_CONTEXT == toplevel ]] || return 1
[[ -t 0 && -t 1 ]] || exit 1
root=${0:A:h}
names=$(command node "$root/names.mjs") || exit 1
export BELUGA_ZLE_NAMES=$names
export BELUGA_ZLE_DIR=$root
export BELUGA_ZLE_PREVIOUS=${ZDOTDIR-}
export ZDOTDIR=$root
exec /bin/zsh -di
