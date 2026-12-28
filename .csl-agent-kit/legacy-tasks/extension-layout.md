---
legacy: true
task_id: extension-layout
reason: empty plan
source_sha256: 8f9cb84ae48200adf5326b16b5ec183f0101aaf021213d8fbd0d1f1ac0a338a6
---

# 修复补全扩展布局并移动可信工具

**归档原因**　已完成但未记录执行计划　·　**原状态**　completed　·　2026-12-15T16:03:05.762Z

[原始记录](../tasks/tasks/extension-layout/task.v2.archive.json)

## 范围

```
设置页布局和入口
```

## 目标

```
[
  {
    "id": "t1",
    "description": "编辑器滚动不遮挡，工具区仅在扩展列表显示，保留操作与多语言"
  }
]
```

## 摘要

```
仅移动既有 CLI 设置组件，固定工具栏并独立滚动表单，修正规则提示。模拟接口布局检查，未执行真实 CLI 或单测。
```

## 结果

```
{
  "t1": "WebKit 940×690、760×540 中德切换与展开、滚动、JSON 编辑共 16 个视图，表单上沿与工具栏间隔 12px，无横向溢出，工具仅在列表显示。见 /tmp/bg-layout.6Yv9ce 两份日志。"
}
```

## 验收

```
{
  "status": "passed",
  "evidence": "pnpm check 十语言 338 条、Vite 构建、git diff --check 通过。原生 WebKit 模拟 Tauri 响应验证两尺寸及中德切换，通用页无可信工具。",
  "at": "2026-12-15T16:03:05.363Z"
}
```
