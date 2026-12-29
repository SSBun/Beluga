---
legacy: true
task_id: rex-ls-visibility
reason: empty plan
source_sha256: e45e4b8045928cad2c343fe9e047e49f8ff4403af3d41b95675ccdcef780788e
---

# Rex 补全显示排查

**归档原因**　已完成但未记录执行计划　·　**原状态**　completed　·　2026-12-16T08:57:53.915Z

[原始记录](../tasks/tasks/rex-ls-visibility/task.v2.archive.json)

## 范围

```
只读分析截图与触发条件
```

## 目标

```
[
  {
    "id": "t1",
    "description": "说明原因范围和判别办法"
  }
]
```

## 摘要

```
合并输入与焦点均可能，不能从截图唯一判定。
```

## 结果

```
{
  "t1": "69a5a3d 工作树，doctor 正常，追踪 PTY 快照、焦点、输入分类和隐藏状态。缺截图当时事件。"
}
```

## 验收

```
{
  "status": "passed",
  "evidence": "复核缓冲区分类和 Rex 多会话条件，未操作用户终端。",
  "at": "2026-12-16T08:57:53.845Z"
}
```
