---
legacy: true
task_id: extension-help
reason: empty plan
source_sha256: abcc38e6d42030d68b523d898dcb7c9b42dc5f189a705bb9790ea5eff8eba69b
---

# 补全扩展帮助与可复制的 AI 生成指南

**归档原因**　已完成但未记录执行计划　·　**原状态**　completed　·　2026-12-15T16:24:23.457Z

[原始记录](../tasks/tasks/extension-help/task.v2.archive.json)

## 范围

```
扩展配置页与十语言指南
```

## 目标

```
[
  {
    "id": "t1",
    "description": "用户能从帮助入口查看配置和导入步骤，并复制含规则约束与实例的独立生成提示词。"
  }
]
```

## 摘要

```
两处帮助入口复用单个组件，十语言提示词包含结构约束和示例，不发送数据。模拟剪贴板，未写真实系统剪贴板，未跑单测。
```

## 结果

```
{
  "t1": "原生 WebKit 760×540 模拟接口下列表和编辑器均可打开指南，复制载荷与全文一致，拒绝时选中 918/918，关闭后保留 just，热切换德文无横向溢出，示例可解析。见 /tmp/bg-layout.6Yv9ce/help.log。"
}
```

## 验收

```
{
  "status": "passed",
  "evidence": "pnpm check 353 条十语言和 TS 校验通过，Vite 构建、差异检查及 WebKit 指引、复制、语言和草稿检查通过。",
  "at": "2026-12-15T16:24:23.021Z"
}
```
