---
legacy: true
task_id: global-commit-rule
reason: empty plan
source_sha256: 3dff11b09595946cd10cdd80a0e0a6e56ebffcb0cd0cc076f4058fadeb0188b3
---

# 全局规则：任务记录与功能一起提交

**归档原因**　已完成但未记录执行计划　·　**原状态**　completed　·　2026-12-19T10:12:02.965Z

[原始记录](../tasks/tasks/global-commit-rule/task.v2.archive.json)

## 范围

```
用户级 Agent Rules
```

## 目标

```
[
  {
    "id": "rule",
    "description": "跨项目注入同一提交及发布前核查规则"
  }
]
```

## 摘要

```
全局规则已原子写入。钩子 active，Beluga 与临时项目各注入一次，内置、用户、项目顺序正确。
```

## 结果

```
{
  "rule": "全局规则已原子写入。钩子 active，Beluga 与临时项目各注入一次，内置、用户、项目顺序正确。"
}
```

## 验收

```
{
  "status": "passed",
  "evidence": "全局规则已原子写入。钩子 active，Beluga 与临时项目各注入一次，内置、用户、项目顺序正确。",
  "at": "2026-12-19T10:12:02.895Z"
}
```
