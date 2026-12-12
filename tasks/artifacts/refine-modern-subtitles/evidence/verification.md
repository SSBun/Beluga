# Modern 行尾短元信息

用户确认长说明在右侧会被截断，因此本轮将行尾限定为简短元信息，说明与路径继续由底栏承载。

modernSuggestionHint不再读取description作为行尾内容。只使用现有候选字段：deprecated显示Deprecated；option的isRepeatable为true或大于1时显示Repeatable；单参数的简短默认值显示Default: value。默认值仅接受不超过6字符的简单值，其他情况留空，不生成虚构标签。优先级为弃用、可重复、默认值，避免同时堆叠多个标签。

行尾改为不可收缩，取消原来的120px截断规则；宽度测量按实际短标签文字计算。Classic与底栏两行展示保持不变，不更改解析、插入、排序或原生输入。

autocomplete包及根TypeScript检查、前端构建和git diff --check通过。未运行单元测试或项目测试套件，本轮未重新进行浏览器或原生界面验收。
