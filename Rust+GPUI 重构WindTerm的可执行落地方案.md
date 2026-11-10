# RiftTerm：Rust + GPUI 重构 WindTerm 的可执行落地方案

我建议将 RiftTerm 定位为一款现代化、跨平台、模块化的终端与远程连接客户端，以 Rust 作为核心开发语言，以 GPUI 作为桌面 UI 框架。

这不是简单地把 WindTerm 的界面重新实现一遍，而是从架构层面重建一个长期可维护的终端软件。

[WindTerm:基于多协议的高性能终端客户端项目 - AtomGit](https://images.openai.com/static-rsc-4/8TEj7AqENCz2xB2yU5EJSQ2j7LEex7foL011XfQDReXTsdhMVYs5iwz4lpb36KmXD9xVaXVz0Priftxkd6wuo6Eey6JjaKhdQ__2vzzCpj3PygTSytwI7JeEIV4PhwyxRPep93VdnTqUlz4aIgezIp8e25kjZZghXItBIBj_IaE?purpose=inline)

[Free SSH Client for Windows](https://images.openai.com/static-rsc-4/6z1IaQyVzqnsSX591gRNnVZVcaZ5wmOTV_9ETDmJUFdOiWqOWl_z65tORQ3BduOve2P5xT5BQqNCad8fZpZibeqgS5E7f3eWai3cgzZfe3T0FosvYTyDqSjn3JKNoCNNq4eIzrIh_jRjDGM_FVoQdXth5B2KCfV5pxO43yvzoNs?purpose=inline)

[Voltius - Local-First SSH & SFTP Client](https://images.openai.com/static-rsc-4/TK7Sfnucs4sJIqM4amW2eh-7Qc8Xm5XkOVlMy-hgAYcEJuiLnmGrrH0ugPIKXxAZ232S6T0pr6yI2oUktk_ZvpVbKxAHpwCFK3hhHBEJvfnls-fKhPEubZvxROyDzr2mEfxwcLz64dX1y21f_SYd6od9-uBfBRLEXUKlJxFznG0?purpose=inline)

12

## 一、项目总体目标

# RiftTerm

Rust + GPUI · Modern Terminal Client

新建项目

核心产品目标

- 跨平台桌面应用：Windows、Linux、macOS
- 高性能终端模拟器
- SSH / Local Shell / SFTP
- 多标签、多会话、分屏
- 现代化 GUI 与会话管理
- 模块化架构，便于后续添加 Telnet、串口、跳板机等功能

### 技术路线

| 模块       | 技术选型                           |
| -------- | ------------------------------ |
| 编程语言     | Rust                           |
| UI 框架    | GPUI                           |
| 异步运行时    | Tokio                          |
| SSH 协议   | russh                          |
| 终端模拟     | vt100 解析器 + 自建终端状态模型           |
| 本地 Shell | Windows ConPTY / Unix PTY      |
| SFTP     | SSH subsystem                  |
| 配置文件     | TOML                           |
| 序列化      | Serde                          |
| 日志       | tracing                        |
| 错误处理     | anyhow + thiserror             |
| 数据库      | SQLite（后期引入）                   |
| 测试       | cargo test + integration tests |

注意：GPUI 负责界面渲染，不建议直接承担终端协议处理、PTY 管理和 SSH 会话逻辑。

## 二、项目架构设计

我建议采用「模块化单体 + Workspace」的方式，而不是一开始就拆成多个独立进程或微服务。

这样既方便个人或小团队开发，又能保证协议模块、终端模块和 UI 模块之间的边界清晰。

### 2.1 总体架构图

\#chatgpt-mermaid-\_r_ar\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;fill:rgb(13, 13, 13);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_ar\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_ar\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_ar\_ .error-icon{fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_ar\_ .error-text{fill:rgb(13, 13, 13);stroke:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_ar\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_ar\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_ar\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_ar\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_ar\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_ar\_ .marker.cross{stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_ar\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;}#chatgpt-mermaid-\_r_ar\_ p{margin:0;}#chatgpt-mermaid-\_r_ar\_ .label{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ .cluster-label text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ .cluster-label span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ .cluster-label span p{background-color:transparent;}#chatgpt-mermaid-\_r_ar\_ .label text,#chatgpt-mermaid-\_r_ar\_ span{fill:rgb(13, 13, 13);color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ .node rect,#chatgpt-mermaid-\_r_ar\_ .node circle,#chatgpt-mermaid-\_r_ar\_ .node ellipse,#chatgpt-mermaid-\_r_ar\_ .node polygon,#chatgpt-mermaid-\_r_ar\_ .node path{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ .rough-node .label text,#chatgpt-mermaid-\_r_ar\_ .node .label text,#chatgpt-mermaid-\_r_ar\_ .image-shape .label,#chatgpt-mermaid-\_r_ar\_ .icon-shape .label{text-anchor:middle;}#chatgpt-mermaid-\_r_ar\_ .node .katex path{fill:#000;stroke:#000;stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ .rough-node .label,#chatgpt-mermaid-\_r_ar\_ .node .label,#chatgpt-mermaid-\_r_ar\_ .image-shape .label,#chatgpt-mermaid-\_r_ar\_ .icon-shape .label{text-align:center;}#chatgpt-mermaid-\_r_ar\_ .node.clickable{cursor:pointer;}#chatgpt-mermaid-\_r_ar\_ .root .anchor path{fill:rgb(143, 143, 143)!important;stroke-width:0;stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_ar\_ .arrowheadPath{fill:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_ar\_ .edgePath .path{stroke:rgb(143, 143, 143);stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ .flowchart-link{stroke:rgb(143, 143, 143);fill:none;}#chatgpt-mermaid-\_r_ar\_ .edgeLabel{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_ar\_ .edgeLabel p{background-color:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_ar\_ .edgeLabel rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_ar\_ .labelBkg{background-color:rgba(252, 252, 252, 0.5);}#chatgpt-mermaid-\_r_ar\_ .cluster rect{fill:rgb(243, 243, 243);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ .cluster text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ .cluster span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ div.mermaidTooltip{position:absolute;text-align:center;max-width:200px;padding:2px;font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:12px;background:rgb(243, 243, 243);border:1px solid rgba(0, 0, 0, 0.1);border-radius:2px;pointer-events:none;z-index:100;}#chatgpt-mermaid-\_r_ar\_ .flowchartTitleText{text-anchor:middle;font-size:18px;fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_ar\_ rect.text{fill:none;stroke-width:0;}#chatgpt-mermaid-\_r_ar\_ .icon-shape,#chatgpt-mermaid-\_r_ar\_ .image-shape{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_ar\_ .icon-shape p,#chatgpt-mermaid-\_r_ar\_ .image-shape p{background-color:rgb(252, 252, 252);padding:2px;}#chatgpt-mermaid-\_r_ar\_ .icon-shape .label rect,#chatgpt-mermaid-\_r_ar\_ .image-shape .label rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_ar\_ .label-icon{display:inline-block;height:1em;overflow:visible;vertical-align:-0.125em;}#chatgpt-mermaid-\_r_ar\_ .node .label-icon path{fill:currentColor;stroke:revert;stroke-width:revert;}#chatgpt-mermaid-\_r_ar\_ .node .neo-node{stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_ar\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_ar\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].node .neo-line path{stroke:rgb(83, 154, 248);filter:none;}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_ar\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_ar\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_ar\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_ar\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_ar\_ .node text{font-size:14px;font-weight:600;letter-spacing:normal;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_ar\_ .edgeLabels text{font-size:13px;font-weight:600;letter-spacing:-0.08px;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_ar\_ .node tspan[font-weight="normal"],#chatgpt-mermaid-\_r_ar\_ .edgeLabels tspan[font-weight="normal"]{font-weight:600;}#chatgpt-mermaid-\_r_ar\_ .edgeLabel .label rect{opacity:1;rx:13px;ry:13px;fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ .node rect,#chatgpt-mermaid-\_r_ar\_ .node circle,#chatgpt-mermaid-\_r_ar\_ .node ellipse,#chatgpt-mermaid-\_r_ar\_ .node polygon,#chatgpt-mermaid-\_r_ar\_ .node path{fill:rgb(229, 243, 255);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_ar\_ .node rect{rx:16px;ry:16px;}#chatgpt-mermaid-\_r_ar\_ .mermaid-decision .label-container{fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-dasharray:2,2;}#chatgpt-mermaid-\_r_ar\_ .edgePaths .flowchart-link{stroke:rgb(143, 143, 143);stroke-width:1px;stroke-linecap:round;stroke-linejoin:round;}#chatgpt-mermaid-\_r_ar\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_ar\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";}Infrastructure LayerDomain LayerApplication CorePresentation Layer · GPUITokio RuntimeConfig / SQLiteOS IntegrationTracing / LoggingTerminal CoreSSH ClientSFTP ClientLocal PTYPort ForwardingAuthenticationSession ManagerWorkspace ManagerCommand / Action SystemConfiguration ServiceApplication Event BusApplication ShellSession SidebarTab ManagerTerminal ViewSFTP ViewSettings View

### 2.2 核心设计原则

| 原则       | 实施要求                        |
| -------- | --------------------------- |
| UI 与业务解耦 | GPUI View 不直接调用 SSH 协议细节    |
| 异步隔离     | 网络 I/O 不阻塞 UI 线程            |
| 会话独立     | 每个 Terminal Session 有独立生命周期 |
| 事件驱动     | Session 状态通过事件更新 UI         |
| 可测试      | 协议与终端核心尽可能不依赖 GPUI          |
| 可扩展      | 协议实现通过统一接口抽象                |
| 可恢复      | 断线、重连、异常关闭均有明确状态            |

### 2.3 会话状态机

SSH 连接状态建议明确设计，不要只使用几个 bool 标记。

\#chatgpt-mermaid-\_r_b2\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;fill:rgb(13, 13, 13);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_b2\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_b2\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_b2\_ .error-icon{fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_b2\_ .error-text{fill:rgb(13, 13, 13);stroke:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_b2\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_b2\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_b2\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_b2\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_b2\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_b2\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_b2\_ .marker.cross{stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_b2\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;}#chatgpt-mermaid-\_r_b2\_ p{margin:0;}#chatgpt-mermaid-\_r_b2\_ defs [id$="-barbEnd"]{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_b2\_ g.stateGroup text{fill:rgb(83, 154, 248);stroke:none;font-size:10px;}#chatgpt-mermaid-\_r_b2\_ g.stateGroup text{fill:rgb(13, 13, 13);stroke:none;font-size:10px;}#chatgpt-mermaid-\_r_b2\_ g.stateGroup .state-title{font-weight:bolder;fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ g.stateGroup rect{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_b2\_ g.stateGroup line{stroke:rgb(143, 143, 143);stroke-width:1;}#chatgpt-mermaid-\_r_b2\_ .transition{stroke:rgb(143, 143, 143);stroke-width:1;fill:none;}#chatgpt-mermaid-\_r_b2\_ .stateGroup .composit{fill:transparent;border-bottom:1px;}#chatgpt-mermaid-\_r_b2\_ .stateGroup .alt-composit{fill:#e0e0e0;border-bottom:1px;}#chatgpt-mermaid-\_r_b2\_ .state-note{stroke:rgb(107, 198, 127);fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_b2\_ .state-note text{fill:rgb(13, 13, 13);stroke:none;font-size:10px;}#chatgpt-mermaid-\_r_b2\_ .stateLabel .box{stroke:none;stroke-width:0;fill:rgb(222, 234, 251);opacity:0.5;}#chatgpt-mermaid-\_r_b2\_ .edgeLabel .label rect{fill:rgb(222, 234, 251);opacity:0.5;}#chatgpt-mermaid-\_r_b2\_ .edgeLabel{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_b2\_ .edgeLabel p{background-color:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_b2\_ .edgeLabel rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_b2\_ .edgeLabel .label text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ .label div .edgeLabel{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ .stateLabel text{fill:rgb(13, 13, 13);font-size:10px;font-weight:bold;}#chatgpt-mermaid-\_r_b2\_ .node circle.state-start{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_b2\_ .node .fork-join{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_b2\_ .node circle.state-end{fill:rgb(83, 154, 248);stroke:transparent;stroke-width:1.5;}#chatgpt-mermaid-\_r_b2\_ .end-state-inner{fill:transparent;stroke-width:1.5;}#chatgpt-mermaid-\_r_b2\_ .node rect{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);stroke-width:1px;}#chatgpt-mermaid-\_r_b2\_ .node polygon{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);stroke-width:1px;}#chatgpt-mermaid-\_r_b2\_ [id$="-barbEnd"]{fill:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_b2\_ .statediagram-cluster rect{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);stroke-width:1px;}#chatgpt-mermaid-\_r_b2\_ .cluster-label,#chatgpt-mermaid-\_r_b2\_ .nodeLabel{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ .statediagram-cluster rect.outer{rx:5px;ry:5px;}#chatgpt-mermaid-\_r_b2\_ .statediagram-state .divider{stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_b2\_ .statediagram-state .title-state{rx:5px;ry:5px;}#chatgpt-mermaid-\_r_b2\_ .statediagram-cluster.statediagram-cluster .inner{fill:transparent;}#chatgpt-mermaid-\_r_b2\_ .statediagram-cluster.statediagram-cluster-alt .inner{fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_b2\_ .statediagram-cluster .inner{rx:0;ry:0;}#chatgpt-mermaid-\_r_b2\_ .statediagram-state rect.basic{rx:5px;ry:5px;}#chatgpt-mermaid-\_r_b2\_ .statediagram-state rect.divider{stroke-dasharray:10,10;fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_b2\_ .note-edge{stroke-dasharray:5;}#chatgpt-mermaid-\_r_b2\_ .statediagram-note rect{fill:rgb(243, 243, 243);stroke:rgb(107, 198, 127);stroke-width:1px;rx:0;ry:0;}#chatgpt-mermaid-\_r_b2\_ .statediagram-note rect{fill:rgb(243, 243, 243);stroke:rgb(107, 198, 127);stroke-width:1px;rx:0;ry:0;}#chatgpt-mermaid-\_r_b2\_ .statediagram-note text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ .statediagram-note .nodeLabel{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ .statediagram .edgeLabel{color:red;}#chatgpt-mermaid-\_r_b2\_ [id$="-dependencyStart"],#chatgpt-mermaid-\_r_b2\_ [id$="-dependencyEnd"]{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);stroke-width:1;}#chatgpt-mermaid-\_r_b2\_ .statediagramTitleText{text-anchor:middle;font-size:18px;fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].statediagram-cluster rect{fill:rgb(222, 234, 251);stroke:url(#chatgpt-mermaid-\_r_b2\_-gradient);stroke-width:1;}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].statediagram-cluster rect.outer{rx:5px;ry:5px;filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_b2\_ .node .neo-node{stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_b2\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_b2\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].node .neo-line path{stroke:rgb(83, 154, 248);filter:none;}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_b2\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_b2\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_b2\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_b2\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_b2\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";}IdleConnectingAuthenticatingConnectedFailedReconnectingClosingClosed

建议定义：

```
pub enum SessionState {
    Idle,
    Connecting,
    Authenticating,
    Connected,
    Reconnecting,
    Failed(String),
    Closing,
    Closed,
}
```

后续 UI 根据状态展示连接动画、错误信息、断线重连按钮等。

## 三、Rust Workspace 目录结构

这里建议在第一天就建立合理的工程结构。

```

riftterm/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── LICENSE
├── .gitignore
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
│
├── assets/
│   ├── icons/
│   ├── fonts/
│   └── themes/
│
├── crates/
│   ├── riftterm-app/
│   │   └── src/
│   │       ├── main.rs
│   │       ├── app.rs
│   │       └── app_state.rs
│   │
│   ├── riftterm-ui/
│   │   └── src/
│   │       ├── shell/
│   │       ├── sidebar/
│   │       ├── tabs/
│   │       ├── terminal/
│   │       ├── sftp/
│   │       ├── settings/
│   │       └── components/
│   │
│   ├── riftterm-core/
│   │   └── src/
│   │       ├── session/
│   │       ├── workspace/
│   │       ├── event/
│   │       ├── action/
│   │       └── config/
│   │
│   ├── riftterm-terminal/
│   │   └── src/
│   │       ├── parser/
│   │       ├── screen/
│   │       ├── grid/
│   │       ├── selection/
│   │       ├── scrollback/
│   │       ├── renderer/
│   │       └── input/
│   │
│   ├── riftterm-ssh/
│   │   └── src/
│   │       ├── client.rs
│   │       ├── channel.rs
│   │       ├── auth.rs
│   │       ├── host_key.rs
│   │       ├── pty.rs
│   │       ├── reconnect.rs
│   │       └── forwarding.rs
│   │
│   ├── riftterm-sftp/
│   │   └── src/
│   │       ├── client.rs
│   │       ├── file_entry.rs
│   │       ├── transfer.rs
│   │       └── transfer_queue.rs
│   │
│   ├── riftterm-local/
│   │   └── src/
│   │       ├── pty.rs
│   │       ├── process.rs
│   │       └── platform/
│   │
│   ├── riftterm-config/
│   │   └── src/
│   │       ├── model.rs
│   │       ├── loader.rs
│   │       └── storage.rs
│   │
│   └── riftterm-platform/
│       └── src/
│           ├── clipboard.rs
│           ├── keyring.rs
│           ├── window.rs
│           └── platform/
│
└── tests/
    ├── ssh_integration/
    └── terminal_integration/

```

### Workspace 依赖关系

\#chatgpt-mermaid-\_r_bi\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;fill:rgb(13, 13, 13);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_bi\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_bi\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_bi\_ .error-icon{fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_bi\_ .error-text{fill:rgb(13, 13, 13);stroke:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_bi\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_bi\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_bi\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_bi\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_bi\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bi\_ .marker.cross{stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bi\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;}#chatgpt-mermaid-\_r_bi\_ p{margin:0;}#chatgpt-mermaid-\_r_bi\_ .label{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ .cluster-label text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ .cluster-label span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ .cluster-label span p{background-color:transparent;}#chatgpt-mermaid-\_r_bi\_ .label text,#chatgpt-mermaid-\_r_bi\_ span{fill:rgb(13, 13, 13);color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ .node rect,#chatgpt-mermaid-\_r_bi\_ .node circle,#chatgpt-mermaid-\_r_bi\_ .node ellipse,#chatgpt-mermaid-\_r_bi\_ .node polygon,#chatgpt-mermaid-\_r_bi\_ .node path{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ .rough-node .label text,#chatgpt-mermaid-\_r_bi\_ .node .label text,#chatgpt-mermaid-\_r_bi\_ .image-shape .label,#chatgpt-mermaid-\_r_bi\_ .icon-shape .label{text-anchor:middle;}#chatgpt-mermaid-\_r_bi\_ .node .katex path{fill:#000;stroke:#000;stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ .rough-node .label,#chatgpt-mermaid-\_r_bi\_ .node .label,#chatgpt-mermaid-\_r_bi\_ .image-shape .label,#chatgpt-mermaid-\_r_bi\_ .icon-shape .label{text-align:center;}#chatgpt-mermaid-\_r_bi\_ .node.clickable{cursor:pointer;}#chatgpt-mermaid-\_r_bi\_ .root .anchor path{fill:rgb(143, 143, 143)!important;stroke-width:0;stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bi\_ .arrowheadPath{fill:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bi\_ .edgePath .path{stroke:rgb(143, 143, 143);stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ .flowchart-link{stroke:rgb(143, 143, 143);fill:none;}#chatgpt-mermaid-\_r_bi\_ .edgeLabel{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_bi\_ .edgeLabel p{background-color:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_bi\_ .edgeLabel rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_bi\_ .labelBkg{background-color:rgba(252, 252, 252, 0.5);}#chatgpt-mermaid-\_r_bi\_ .cluster rect{fill:rgb(243, 243, 243);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ .cluster text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ .cluster span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ div.mermaidTooltip{position:absolute;text-align:center;max-width:200px;padding:2px;font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:12px;background:rgb(243, 243, 243);border:1px solid rgba(0, 0, 0, 0.1);border-radius:2px;pointer-events:none;z-index:100;}#chatgpt-mermaid-\_r_bi\_ .flowchartTitleText{text-anchor:middle;font-size:18px;fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bi\_ rect.text{fill:none;stroke-width:0;}#chatgpt-mermaid-\_r_bi\_ .icon-shape,#chatgpt-mermaid-\_r_bi\_ .image-shape{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_bi\_ .icon-shape p,#chatgpt-mermaid-\_r_bi\_ .image-shape p{background-color:rgb(252, 252, 252);padding:2px;}#chatgpt-mermaid-\_r_bi\_ .icon-shape .label rect,#chatgpt-mermaid-\_r_bi\_ .image-shape .label rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_bi\_ .label-icon{display:inline-block;height:1em;overflow:visible;vertical-align:-0.125em;}#chatgpt-mermaid-\_r_bi\_ .node .label-icon path{fill:currentColor;stroke:revert;stroke-width:revert;}#chatgpt-mermaid-\_r_bi\_ .node .neo-node{stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_bi\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_bi\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].node .neo-line path{stroke:rgb(83, 154, 248);filter:none;}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_bi\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_bi\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bi\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_bi\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bi\_ .node text{font-size:14px;font-weight:600;letter-spacing:normal;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_bi\_ .edgeLabels text{font-size:13px;font-weight:600;letter-spacing:-0.08px;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_bi\_ .node tspan[font-weight="normal"],#chatgpt-mermaid-\_r_bi\_ .edgeLabels tspan[font-weight="normal"]{font-weight:600;}#chatgpt-mermaid-\_r_bi\_ .edgeLabel .label rect{opacity:1;rx:13px;ry:13px;fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ .node rect,#chatgpt-mermaid-\_r_bi\_ .node circle,#chatgpt-mermaid-\_r_bi\_ .node ellipse,#chatgpt-mermaid-\_r_bi\_ .node polygon,#chatgpt-mermaid-\_r_bi\_ .node path{fill:rgb(229, 243, 255);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_bi\_ .node rect{rx:16px;ry:16px;}#chatgpt-mermaid-\_r_bi\_ .mermaid-decision .label-container{fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-dasharray:2,2;}#chatgpt-mermaid-\_r_bi\_ .edgePaths .flowchart-link{stroke:rgb(143, 143, 143);stroke-width:1px;stroke-linecap:round;stroke-linejoin:round;}#chatgpt-mermaid-\_r_bi\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bi\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";}riftterm-appriftterm-uiriftterm-coreriftterm-terminalriftterm-sshriftterm-sftpriftterm-localriftterm-configriftterm-platform

注意：依赖方向不能反过来。例如 `riftterm-ssh` 不应该依赖 `riftterm-ui`，终端核心也不应该依赖 GPUI。

## 四、终端核心：这是项目最重要的技术难点

我建议不要一开始就自己实现所有 VT 协议，而是先用成熟的 VT Parser 建立 MVP，然后逐步替换或增强核心能力。

### 4.1 终端模块的分层

\#chatgpt-mermaid-\_r_bp\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;fill:rgb(13, 13, 13);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_bp\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_bp\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_bp\_ .error-icon{fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_bp\_ .error-text{fill:rgb(13, 13, 13);stroke:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_bp\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_bp\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_bp\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_bp\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_bp\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bp\_ .marker.cross{stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bp\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;}#chatgpt-mermaid-\_r_bp\_ p{margin:0;}#chatgpt-mermaid-\_r_bp\_ .label{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ .cluster-label text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ .cluster-label span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ .cluster-label span p{background-color:transparent;}#chatgpt-mermaid-\_r_bp\_ .label text,#chatgpt-mermaid-\_r_bp\_ span{fill:rgb(13, 13, 13);color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ .node rect,#chatgpt-mermaid-\_r_bp\_ .node circle,#chatgpt-mermaid-\_r_bp\_ .node ellipse,#chatgpt-mermaid-\_r_bp\_ .node polygon,#chatgpt-mermaid-\_r_bp\_ .node path{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ .rough-node .label text,#chatgpt-mermaid-\_r_bp\_ .node .label text,#chatgpt-mermaid-\_r_bp\_ .image-shape .label,#chatgpt-mermaid-\_r_bp\_ .icon-shape .label{text-anchor:middle;}#chatgpt-mermaid-\_r_bp\_ .node .katex path{fill:#000;stroke:#000;stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ .rough-node .label,#chatgpt-mermaid-\_r_bp\_ .node .label,#chatgpt-mermaid-\_r_bp\_ .image-shape .label,#chatgpt-mermaid-\_r_bp\_ .icon-shape .label{text-align:center;}#chatgpt-mermaid-\_r_bp\_ .node.clickable{cursor:pointer;}#chatgpt-mermaid-\_r_bp\_ .root .anchor path{fill:rgb(143, 143, 143)!important;stroke-width:0;stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bp\_ .arrowheadPath{fill:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bp\_ .edgePath .path{stroke:rgb(143, 143, 143);stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ .flowchart-link{stroke:rgb(143, 143, 143);fill:none;}#chatgpt-mermaid-\_r_bp\_ .edgeLabel{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_bp\_ .edgeLabel p{background-color:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_bp\_ .edgeLabel rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_bp\_ .labelBkg{background-color:rgba(252, 252, 252, 0.5);}#chatgpt-mermaid-\_r_bp\_ .cluster rect{fill:rgb(243, 243, 243);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ .cluster text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ .cluster span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ div.mermaidTooltip{position:absolute;text-align:center;max-width:200px;padding:2px;font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:12px;background:rgb(243, 243, 243);border:1px solid rgba(0, 0, 0, 0.1);border-radius:2px;pointer-events:none;z-index:100;}#chatgpt-mermaid-\_r_bp\_ .flowchartTitleText{text-anchor:middle;font-size:18px;fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_bp\_ rect.text{fill:none;stroke-width:0;}#chatgpt-mermaid-\_r_bp\_ .icon-shape,#chatgpt-mermaid-\_r_bp\_ .image-shape{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_bp\_ .icon-shape p,#chatgpt-mermaid-\_r_bp\_ .image-shape p{background-color:rgb(252, 252, 252);padding:2px;}#chatgpt-mermaid-\_r_bp\_ .icon-shape .label rect,#chatgpt-mermaid-\_r_bp\_ .image-shape .label rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_bp\_ .label-icon{display:inline-block;height:1em;overflow:visible;vertical-align:-0.125em;}#chatgpt-mermaid-\_r_bp\_ .node .label-icon path{fill:currentColor;stroke:revert;stroke-width:revert;}#chatgpt-mermaid-\_r_bp\_ .node .neo-node{stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_bp\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_bp\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].node .neo-line path{stroke:rgb(83, 154, 248);filter:none;}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_bp\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_bp\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bp\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_bp\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_bp\_ .node text{font-size:14px;font-weight:600;letter-spacing:normal;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_bp\_ .edgeLabels text{font-size:13px;font-weight:600;letter-spacing:-0.08px;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_bp\_ .node tspan[font-weight="normal"],#chatgpt-mermaid-\_r_bp\_ .edgeLabels tspan[font-weight="normal"]{font-weight:600;}#chatgpt-mermaid-\_r_bp\_ .edgeLabel .label rect{opacity:1;rx:13px;ry:13px;fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ .node rect,#chatgpt-mermaid-\_r_bp\_ .node circle,#chatgpt-mermaid-\_r_bp\_ .node ellipse,#chatgpt-mermaid-\_r_bp\_ .node polygon,#chatgpt-mermaid-\_r_bp\_ .node path{fill:rgb(229, 243, 255);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_bp\_ .node rect{rx:16px;ry:16px;}#chatgpt-mermaid-\_r_bp\_ .mermaid-decision .label-container{fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-dasharray:2,2;}#chatgpt-mermaid-\_r_bp\_ .edgePaths .flowchart-link{stroke:rgb(143, 143, 143);stroke-width:1px;stroke-linecap:round;stroke-linejoin:round;}#chatgpt-mermaid-\_r_bp\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_bp\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";}Keyboard / Mouse InputInput MapperSSH Channel / Local PTYVT ParserTerminal GridScrollback BufferGPUI Terminal Renderer

### 4.2 推荐实现顺序

| 阶段  | 功能                      |
| --- | ----------------------- |
| T1  | 基本 VT100/ANSI 控制序列      |
| T2  | 光标移动、颜色、字符擦除            |
| T3  | 256 色、True Color        |
| T4  | Unicode、CJK、Emoji 宽字符   |
| T5  | 滚动缓冲区                   |
| T6  | 选择、复制、粘贴                |
| T7  | 鼠标协议                    |
| T8  | Alternate Screen Buffer |
| T9  | Resize、自动换行             |
| T10 | xterm 扩展、终端兼容性测试        |

这里要特别强调：

VT Parser 只负责把输入字节流转为终端状态，并不等于完整的终端模拟器。

你还需要处理：

- 字符宽度计算
- 光标状态
- 主/备用屏幕
- 滚动区域
- 终端输入编码
- 鼠标事件编码
- 终端尺寸变化
- 终端渲染性能

`vt100` crate 可以作为初期解析器选择，它已经提供字节流解析、Screen 和 Cell 等基础能力。

[image](https://www.google.com/s2/favicons?domain=https://docs.rs\&sz=32)

Rust+1



### 4.3 GPUI 终端渲染建议

终端不建议用普通文本组件实现。

建议建立自定义 Terminal View：

- 基于单元格 Grid 绘制。
- 使用固定宽度字体。
- 每个 Cell 保存字符、前景色、背景色、属性。
- 仅绘制可见区域。
- 支持选择区域高亮。
- 支持光标闪烁。
- 使用 dirty region 或行级更新降低重绘成本。

终端渲染结构：

```
pub struct TerminalCell {
    pub chars: String,
    pub foreground: Color,
    pub background: Color,
    pub attributes: CellAttributes,
}

pub struct TerminalGrid {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<TerminalCell>,
}

pub struct TerminalViewState {
    pub grid: TerminalGrid,
    pub cursor: CursorState,
    pub selection: Option<Selection>,
    pub scroll_offset: usize,
}
```

这是逻辑示例，真正实现时应优化字符存储，避免每个 Cell 持有独立 String 带来较大的内存开销。

## 五、SSH 模块设计

### 5.1 SSH 核心能力

MVP 必须具备：

- SSH v2 连接
- 密码认证
- 公钥认证
- PTY 请求
- Shell Channel
- 终端尺寸调整
- Host Key 验证
- 断开连接
- 错误提示

之后增加：

- SSH Agent
- ProxyJump
- ProxyCommand
- SOCKS5 / HTTP Proxy
- Local / Remote / Dynamic Port Forwarding
- Keepalive
- 自动重连
- 多跳连接

推荐 `russh`。它是基于 Tokio/Futures 的 Rust SSH 客户端和服务端实现，支持 SSH Channel、认证以及端口转发等能力。

[image](https://www.google.com/s2/favicons?domain=https://docs.rs\&sz=32)

Rust+1



### 5.2 SSH 数据流

Terminal CoreSSH ServerSSH ClientSession ManagerGPUITerminal CoreSSH ServerSSH ClientSession ManagerGPUI#chatgpt-mermaid-\_r_c5\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;fill:rgb(13, 13, 13);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_c5\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_c5\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_c5\_ .error-icon{fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_c5\_ .error-text{fill:rgb(13, 13, 13);stroke:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_c5\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_c5\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_c5\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_c5\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_c5\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_c5\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_c5\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ .marker.cross{stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;}#chatgpt-mermaid-\_r_c5\_ p{margin:0;}#chatgpt-mermaid-\_r_c5\_ .actor{stroke:rgb(83, 154, 248);fill:rgb(222, 234, 251);stroke-width:1;}#chatgpt-mermaid-\_r_c5\_ rect.actor.outer-path[data-look="neo"]{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_c5\_ rect.note[data-look="neo"]{stroke:rgb(107, 198, 127);fill:rgb(243, 243, 243);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_c5\_ text.actor>tspan{fill:rgb(13, 13, 13);stroke:none;}#chatgpt-mermaid-\_r_c5\_ .actor-line{stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ .innerArc{stroke-width:1.5;stroke-dasharray:none;}#chatgpt-mermaid-\_r_c5\_ .messageLine0{stroke-width:1.5;stroke-dasharray:none;stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ .messageLine1{stroke-width:1.5;stroke-dasharray:2,2;stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ [id$="-arrowhead"] path{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ .sequenceNumber{fill:#707070;}#chatgpt-mermaid-\_r_c5\_ [id$="-sequencenumber"]{fill:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ [id$="-crosshead"] path{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_c5\_ .messageText{fill:rgb(13, 13, 13);stroke:none;}#chatgpt-mermaid-\_r_c5\_ .labelBox{stroke:rgba(0, 0, 0, 0.1);fill:rgb(252, 252, 252);filter:none;}#chatgpt-mermaid-\_r_c5\_ .labelText,#chatgpt-mermaid-\_r_c5\_ .labelText>tspan{fill:rgb(13, 13, 13);stroke:none;}#chatgpt-mermaid-\_r_c5\_ .loopText,#chatgpt-mermaid-\_r_c5\_ .loopText>tspan{fill:rgb(13, 13, 13);stroke:none;}#chatgpt-mermaid-\_r_c5\_ .sectionTitle,#chatgpt-mermaid-\_r_c5\_ .sectionTitle>tspan{fill:rgb(13, 13, 13);stroke:none;}#chatgpt-mermaid-\_r_c5\_ .loopLine{stroke-width:2px;stroke-dasharray:2,2;stroke:rgba(0, 0, 0, 0.1);fill:rgba(0, 0, 0, 0.1);}#chatgpt-mermaid-\_r_c5\_ .note{stroke:rgb(107, 198, 127);fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_c5\_ .noteText,#chatgpt-mermaid-\_r_c5\_ .noteText>tspan{fill:rgb(13, 13, 13);stroke:none;font-weight:normal;}#chatgpt-mermaid-\_r_c5\_ .activation0{fill:rgb(243, 243, 243);stroke:hsl(0, 0%, 85.2941176471%);}#chatgpt-mermaid-\_r_c5\_ .activation1{fill:rgb(243, 243, 243);stroke:hsl(0, 0%, 85.2941176471%);}#chatgpt-mermaid-\_r_c5\_ .activation2{fill:rgb(243, 243, 243);stroke:hsl(0, 0%, 85.2941176471%);}#chatgpt-mermaid-\_r_c5\_ .actorPopupMenu{position:absolute;}#chatgpt-mermaid-\_r_c5\_ .actorPopupMenuPanel{position:absolute;fill:rgb(222, 234, 251);box-shadow:0px 8px 16px 0px rgba(0,0,0,0.2);filter:drop-shadow(3px 5px 2px rgb(0 0 0 / 0.4));}#chatgpt-mermaid-\_r_c5\_ .actor-man circle,#chatgpt-mermaid-\_r_c5\_ line{fill:rgb(222, 234, 251);stroke-width:2px;}#chatgpt-mermaid-\_r_c5\_ g rect.rect{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_c5\_ .node .neo-node{stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_c5\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_c5\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].node .neo-line path{stroke:rgb(83, 154, 248);filter:none;}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_c5\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_c5\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_c5\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_c5\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_c5\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";}Connect(SessionConfig)Establish ConnectionSSH HandshakeHost KeyHost Key VerificationAccept Host KeyAuthenticationAuth SuccessOpen PTY ChannelShell RequestTerminal OutputReceive BytesTerminal State UpdateUser InputWrite Channel

Host Key 验证必须设计为正式流程，不应默认接受未知或变化的主机密钥。

## 六、MVP 版本范围与开发里程碑

我建议先完成一款真正能日常使用的 SSH 终端，而不是在第一版就追求 WindTerm 的全部功能。

### 6.1 MVP 功能范围

第一版必须实现

| 功能            | MVP    |
| ------------- | ------ |
| GPUI 主窗口      | 是      |
| 左侧会话列表        | 是      |
| 会话新建、编辑、删除    | 是      |
| SSH 密码登录      | 是      |
| SSH 公钥登录      | 是      |
| 终端输入输出        | 是      |
| ANSI 颜色       | 是      |
| Unicode / CJK | 是      |
| 多标签           | 是      |
| 终端滚动          | 是      |
| 复制 / 粘贴       | 是      |
| Host Key 验证   | 是      |
| 本地 Shell      | 是      |
| SFTP 文件传输     | 否，第二阶段 |
| 分屏            | 否，第二阶段 |
| SSH Agent     | 否，第二阶段 |
| 端口转发          | 否，第二阶段 |
| 插件系统          | 否，后期   |

### 6.2 开发阶段计划

以下是以一名熟悉 Rust 的开发者为基准的粗略估算，不是保证工期。

阶段 0：工程基础

第 1 周

1 周

- 创建 GitHub 仓库
- Rust Workspace 初始化
- GPUI 主窗口
- 统一主题、字体、图标
- CI 编译检查

  阶段 1：终端原型

  第 2–3 周

  2 周
- Terminal Grid
- VT Parser
- GPUI 终端绘制
- ANSI 颜色
- 光标移动
- 本地 PTY

  阶段 2：SSH 核心

  第 4–6 周

  3 周
- russh 集成
- SSH 认证
- PTY / Shell Channel
- 主机密钥验证
- 连接状态管理
- SSH 终端尺寸同步

  阶段 3：应用框架

  第 7–8 周

  2 周
- 会话管理器
- 多标签
- 配置持久化
- 主题系统
- 快捷键

  阶段 4：日常可用版本

  第 9–10 周

  2 周
- 终端选择与复制粘贴
- 滚动缓冲区
- 断线错误处理
- 稳定性测试
- Windows 发布包
- RiftTerm 0.1.0

预估：约 10 周完成第一款可日常使用的 MVP。若对终端兼容性要求高，实际时间可能明显延长。

## 七、第二阶段功能规划

MVP 稳定后，再按照使用价值逐步扩展。

RiftTerm 0.2.x

文件传输

- SFTP 文件管理器
- 上传 / 下载队列
- 传输进度
- 文件权限、重命名、删除
- 拖拽上传

  RiftTerm 0.3.x

  会话增强
- SSH Agent
- ProxyJump / ProxyCommand
- SOCKS5 / HTTP Proxy
- Local / Remote Port Forwarding
- 自动重连

  RiftTerm 0.4.x

  效率功能
- 水平 / 垂直分屏
- 命令面板
- 会话搜索
- 命令片段
- 多会话同步输入

  RiftTerm 0.5.x

  扩展协议
- Telnet
- Serial
- Raw TCP
- Tmux 集成
- 插件系统预研

这里的功能清单参考了 WindTerm 公开介绍中的 SSH、Shell、SFTP、端口转发、分屏、会话管理等能力，但应作为功能对标，不是直接照搬实现。

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## 八、创建仓库后第一周的具体任务

这部分可以直接作为 GitHub Issues 的初始任务清单。

### Milestone: `M0 - Project Bootstrap`

Day 1：仓库和工程初始化

创建 GitHub 仓库 `riftterm`

初始化 Rust Workspace

添加 rust-toolchain.toml

建立各 crate 目录

配置 GitHub Actions CI

Day 2：GPUI 主窗口

创建 Application

创建 MainWindow

实现 Sidebar

实现 TabBar

实现状态栏

Day 3：基础 UI 组件

Button

Input

Modal

Context Menu

统一颜色和间距规范

Day 4：本地终端验证

确定 Windows PTY 方案

启动 PowerShell

接收 PTY 输出

向 PTY 发送用户输入

Day 5：完成首个可运行 Demo

主窗口 + 本地终端

终端基本渲染

首次 GitHub 提交

创建 M1 里程碑

## 九、仓库初始化命令

如果使用 Git Bash / MINGW64，可以直接开始：

```
mkdir riftterm
cd riftterm

git init

mkdir -p crates/riftterm-app/src
mkdir -p crates/riftterm-ui/src
mkdir -p crates/riftterm-core/src
mkdir -p crates/riftterm-terminal/src
mkdir -p crates/riftterm-ssh/src
mkdir -p crates/riftterm-sftp/src
mkdir -p crates/riftterm-local/src
mkdir -p crates/riftterm-config/src
mkdir -p crates/riftterm-platform/src

cargo new crates/riftterm-app --bin
cargo new crates/riftterm-ui --lib
cargo new crates/riftterm-core --lib
cargo new crates/riftterm-terminal --lib
cargo new crates/riftterm-ssh --lib
cargo new crates/riftterm-sftp --lib
cargo new crates/riftterm-local --lib
cargo new crates/riftterm-config --lib
cargo new crates/riftterm-platform --lib
```

然后根目录 `Cargo.toml`：

```
[workspace]
resolver = "2"

members = [
    "crates/riftterm-app",
    "crates/riftterm-ui",
    "crates/riftterm-core",
    "crates/riftterm-terminal",
    "crates/riftterm-ssh",
    "crates/riftterm-sftp",
    "crates/riftterm-local",
    "crates/riftterm-config",
    "crates/riftterm-platform",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "Apache-2.0"
```

之后根据实际使用的 GPUI 分发版本添加依赖。

## 十、几个必须提前规避的技术风险

高风险

GPUI 版本与跨平台支持

GPUI 仍在活跃开发，官方上游也处于 pre-1.0 阶段，API 可能发生破坏性变更。

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



建议：

- 固定依赖版本与 Git revision。
- 建立 Windows、Linux、macOS 编译矩阵。
- 不要在开发中频繁升级 GPUI。
- 在项目初期验证目标操作系统的渲染、窗口、输入、IME 能力。

高风险

终端性能与兼容性

大量输出、vim、tmux、PowerShell、CJK 和 Emoji 都可能暴露终端实现缺陷。

建议将 Terminal Core 独立成 crate，单独进行兼容性测试和基准测试。

中高风险

PTY 平台差异

Windows 与 Unix 的 PTY 实现差异较大。

建议设计统一的 `PtyBackend` 接口，Windows 使用 ConPTY，Unix 使用 PTY 系统接口或成熟库。

中高风险

SSH 凭据安全

不要在 TOML 配置文件里明文保存 SSH 密码。

建议使用系统 Credential Manager、Keychain 或 Secret Service，配置文件只保存凭据引用。主机密钥必须支持持久化校验。

需要审查

WindTerm 的代码与许可证

WindTerm 仓库公开说明其部分源代码使用 Apache-2.0，但排除了 thirdparty 目录，并且注明是部分开源项目。

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



如果采用重构路线，应先明确是否借鉴功能、协议行为，还是实际复用代码。对源代码和第三方依赖分别进行许可证审查，不应默认整个仓库都能自由复用。

## 十一、GPUI 依赖选择建议

这一步建议在仓库正式开始大量开发前做一次技术验证。

可以考察的两个方向

- [GPUI 官方上游](https://github.com/zed-industries/zed/tree/main/crates/gpui?utm_source=chatgpt.com)：优先关注官方维护路线，但需要自己解决版本固定与应用集成。
- [GPUI-CE](https://docs.rs/gpui-ce/latest/gpui/?utm_source=chatgpt.com)：面向独立应用的社区分发方案，提供独立包与平台层。需要评估其 API 与上游差异。

  [image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

  GitHub+1



我的建议是：先做一个 3 天左右的 GPUI 技术验证 Demo，验证窗口、字体、键盘事件、自定义绘制、PTY 输出。确认之后再冻结依赖方案。

## 十二、最终项目路线

\#chatgpt-mermaid-\_r_cl\_{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;fill:rgb(13, 13, 13);}@keyframes edge-animation-frame{from{stroke-dashoffset:0;}}@keyframes dash{to{stroke-dashoffset:0;}}#chatgpt-mermaid-\_r_cl\_ .edge-animation-slow{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 50s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_cl\_ .edge-animation-fast{stroke-dasharray:9,5!important;stroke-dashoffset:900;animation:dash 20s linear infinite;stroke-linecap:round;}#chatgpt-mermaid-\_r_cl\_ .error-icon{fill:rgb(243, 243, 243);}#chatgpt-mermaid-\_r_cl\_ .error-text{fill:rgb(13, 13, 13);stroke:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ .edge-thickness-normal{stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ .edge-thickness-thick{stroke-width:3.5px;}#chatgpt-mermaid-\_r_cl\_ .edge-pattern-solid{stroke-dasharray:0;}#chatgpt-mermaid-\_r_cl\_ .edge-thickness-invisible{stroke-width:0;fill:none;}#chatgpt-mermaid-\_r_cl\_ .edge-pattern-dashed{stroke-dasharray:3;}#chatgpt-mermaid-\_r_cl\_ .edge-pattern-dotted{stroke-dasharray:2;}#chatgpt-mermaid-\_r_cl\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_cl\_ .marker.cross{stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_cl\_ svg{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:16px;}#chatgpt-mermaid-\_r_cl\_ p{margin:0;}#chatgpt-mermaid-\_r_cl\_ .label{font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ .cluster-label text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ .cluster-label span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ .cluster-label span p{background-color:transparent;}#chatgpt-mermaid-\_r_cl\_ .label text,#chatgpt-mermaid-\_r_cl\_ span{fill:rgb(13, 13, 13);color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ .node rect,#chatgpt-mermaid-\_r_cl\_ .node circle,#chatgpt-mermaid-\_r_cl\_ .node ellipse,#chatgpt-mermaid-\_r_cl\_ .node polygon,#chatgpt-mermaid-\_r_cl\_ .node path{fill:rgb(222, 234, 251);stroke:rgb(83, 154, 248);stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ .rough-node .label text,#chatgpt-mermaid-\_r_cl\_ .node .label text,#chatgpt-mermaid-\_r_cl\_ .image-shape .label,#chatgpt-mermaid-\_r_cl\_ .icon-shape .label{text-anchor:middle;}#chatgpt-mermaid-\_r_cl\_ .node .katex path{fill:#000;stroke:#000;stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ .rough-node .label,#chatgpt-mermaid-\_r_cl\_ .node .label,#chatgpt-mermaid-\_r_cl\_ .image-shape .label,#chatgpt-mermaid-\_r_cl\_ .icon-shape .label{text-align:center;}#chatgpt-mermaid-\_r_cl\_ .node.clickable{cursor:pointer;}#chatgpt-mermaid-\_r_cl\_ .root .anchor path{fill:rgb(143, 143, 143)!important;stroke-width:0;stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_cl\_ .arrowheadPath{fill:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_cl\_ .edgePath .path{stroke:rgb(143, 143, 143);stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ .flowchart-link{stroke:rgb(143, 143, 143);fill:none;}#chatgpt-mermaid-\_r_cl\_ .edgeLabel{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_cl\_ .edgeLabel p{background-color:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_cl\_ .edgeLabel rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_cl\_ .labelBkg{background-color:rgba(252, 252, 252, 0.5);}#chatgpt-mermaid-\_r_cl\_ .cluster rect{fill:rgb(243, 243, 243);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ .cluster text{fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ .cluster span{color:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ div.mermaidTooltip{position:absolute;text-align:center;max-width:200px;padding:2px;font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";font-size:12px;background:rgb(243, 243, 243);border:1px solid rgba(0, 0, 0, 0.1);border-radius:2px;pointer-events:none;z-index:100;}#chatgpt-mermaid-\_r_cl\_ .flowchartTitleText{text-anchor:middle;font-size:18px;fill:rgb(13, 13, 13);}#chatgpt-mermaid-\_r_cl\_ rect.text{fill:none;stroke-width:0;}#chatgpt-mermaid-\_r_cl\_ .icon-shape,#chatgpt-mermaid-\_r_cl\_ .image-shape{background-color:rgb(252, 252, 252);text-align:center;}#chatgpt-mermaid-\_r_cl\_ .icon-shape p,#chatgpt-mermaid-\_r_cl\_ .image-shape p{background-color:rgb(252, 252, 252);padding:2px;}#chatgpt-mermaid-\_r_cl\_ .icon-shape .label rect,#chatgpt-mermaid-\_r_cl\_ .image-shape .label rect{opacity:0.5;background-color:rgb(252, 252, 252);fill:rgb(252, 252, 252);}#chatgpt-mermaid-\_r_cl\_ .label-icon{display:inline-block;height:1em;overflow:visible;vertical-align:-0.125em;}#chatgpt-mermaid-\_r_cl\_ .node .label-icon path{fill:currentColor;stroke:revert;stroke-width:revert;}#chatgpt-mermaid-\_r_cl\_ .node .neo-node{stroke:rgb(83, 154, 248);}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].node rect,#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].cluster rect,#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].node polygon{stroke:url(#chatgpt-mermaid-\_r_cl\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].swimlane.cluster rect{filter:none;}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].node path{stroke:url(#chatgpt-mermaid-\_r_cl\_-gradient);stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].node .outer-path{filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].node .neo-line path{stroke:rgb(83, 154, 248);filter:none;}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].node circle{stroke:url(#chatgpt-mermaid-\_r_cl\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].node circle .state-start{fill:#000000;}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].icon-shape .icon{fill:url(#chatgpt-mermaid-\_r_cl\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_cl\_ [data-look="neo"].icon-shape .icon-neo path{stroke:url(#chatgpt-mermaid-\_r_cl\_-gradient);filter:drop-shadow( 1px 2px 2px rgba(185,185,185,1));}#chatgpt-mermaid-\_r_cl\_ .node text{font-size:14px;font-weight:600;letter-spacing:normal;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_cl\_ .edgeLabels text{font-size:13px;font-weight:600;letter-spacing:-0.08px;fill:rgb(0, 79, 153);}#chatgpt-mermaid-\_r_cl\_ .node tspan[font-weight="normal"],#chatgpt-mermaid-\_r_cl\_ .edgeLabels tspan[font-weight="normal"]{font-weight:600;}#chatgpt-mermaid-\_r_cl\_ .edgeLabel .label rect{opacity:1;rx:13px;ry:13px;fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ .node rect,#chatgpt-mermaid-\_r_cl\_ .node circle,#chatgpt-mermaid-\_r_cl\_ .node ellipse,#chatgpt-mermaid-\_r_cl\_ .node polygon,#chatgpt-mermaid-\_r_cl\_ .node path{fill:rgb(229, 243, 255);stroke:rgba(0, 0, 0, 0.1);stroke-width:1px;}#chatgpt-mermaid-\_r_cl\_ .node rect{rx:16px;ry:16px;}#chatgpt-mermaid-\_r_cl\_ .mermaid-decision .label-container{fill:rgb(245, 250, 255);stroke:rgb(206, 219, 229);stroke-dasharray:2,2;}#chatgpt-mermaid-\_r_cl\_ .edgePaths .flowchart-link{stroke:rgb(143, 143, 143);stroke-width:1px;stroke-linecap:round;stroke-linejoin:round;}#chatgpt-mermaid-\_r_cl\_ .marker{fill:rgb(143, 143, 143);stroke:rgb(143, 143, 143);}#chatgpt-mermaid-\_r_cl\_ :root{--mermaid-font-family:-apple-system-body,ui-sans-serif,-apple-system,system-ui,"Segoe UI",Helvetica,"Apple Color Emoji",Arial,sans-serif,"Segoe UI Emoji","Segoe UI Symbol";}创建 RiftTerm 仓库GPUI 技术验证工程架构搭建Terminal CoreLocal ShellSSH ClientSession ManagerMVP 0.1.0SFTP 0.2.x分屏与转发 0.3.x跨平台完善RiftTerm 1.0

最关键的决策：先做 GPUI + Local PTY + Terminal Core 的可运行原型，再进入 SSH。
这可以尽早暴露 GPUI 与终端渲染之间的集成问题，避免 SSH、会话管理、配置、UI 全部开发后才发现终端架构需要重做。