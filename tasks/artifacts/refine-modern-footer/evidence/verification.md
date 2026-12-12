# Modern 图标与底栏调整

按用户截图调整Modern候选：默认图标从15px缩为12px（保持原15px图标列与文字起点）；去掉底栏分隔线，叠加5%文字色得到适配深浅色的轻微底色；底栏高度随内容增长，文字最多两行，超出省略，title保留全文。Classic分支不变。

修改范围：Suggestion.tsx的Modern图标、Description.tsx的Modern尺寸、modern.css的Modern底栏。未修改候选数据、补全插入或原生输入逻辑。

已使用ego-browser加载实际React组件及项目CSS，配合明确标记的模拟IPC验证前端；不是原生应用或终端输入验收。[预览截图](preview.png)、[完整原图](preview-original.jpg)和[布局观测](metrics.json)已保存。短路径底栏26px，长路径两行46px，文字20px/40px，分隔线0px，图标12×12px。深浅色底色分别采用对应文字颜色5%叠加。

根TypeScript检查、autocomplete包TypeScript检查、前端构建和git diff --check通过，未运行单元测试或项目测试套件。复用已有Vite服务，未启动原生应用或新输入拦截实例；预览浏览器空间已关闭。
