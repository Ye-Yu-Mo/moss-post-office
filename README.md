# 苔藓邮局 · Moss Post Office

一个 2D 的放置 + 卡牌 roguelike 小游戏：白天在邮局盖戳、送信、经营邮路，夜里带一副邮差牌穿过雾湖。

![苔藓邮局](docs/screenshot.webp)

- 天气：五种天气（晴/顺风/小雨/薄雾/黄昏），各有独立 AI 场景图，轮换时淡入淡出
- 交互：房间式导航（邮局 / 镇口 / 邮路 / 守夜），hash 路由，核心玩法不再用弹窗承载
- 前端：Vite + Vue 3（镇口 / 账号 / 订单 / 邮册 / 月亮 / 工坊 / 远行 / 守夜 / 选种 / 好友后院 / 行前准备 / 事件 / 串门 / 明信片 / 确认弹窗已迁移，盖戳台仍为原生）+ 原生 DOM/CSS + PixiJS 环境粒子（`web/`）
- 后端：Rust + axum + PostgreSQL 16，只做账号、云存档和事件（`server/`）
- 线上 <http://47.92.150.181:17321/>：`serve.py` 同源反代 `/api` 到本机 17322
- 远行：20 张邮差牌（都有独立卡面）、3 件遗物（图标）、3 种行前准备（图标）、4 段路况 / 3 个精英 / 4 个 Boss、5 个路遇事件；开局生成整条 6 段路线图（雨/路/夜/风/营/集/遇/精/终），每段二选一，走过的节点会点亮；遭遇战是简化版杀戮尖塔：每回合 3 点灯油、每张牌 1 点，敌人有雾量（HP）和下一击意图，护信挡伤害，清空雾就过站；雾影用现有 4 帧影子动画，出牌有抬牌、伤害跳字、意图脉冲和受击抖动；营地可以把一种牌改良（本趟同名牌效果 +1）；路线会按选择分叉：第 3/5 段必定是战斗，前一段若战斗，下一处会多出精英选项；若歇脚/集市/路遇，则只有普通路况
- 上手引导：第一次远行的第一处雾只有 4 点，一回合就能打散；路线只给两条，规则收在「怎么打」折叠里，行前准备可以跳过
- 随机事件：10 个带条件的小故事（雨天末班车、守夜人的敲门、空座位等），每个 3 个选择
- 远行材料（纸 / 蜡 / 布）：路况掉落，行前准备消耗，换牌、护信或加固邮袋
- 材料工坊：用纸 / 蜡 / 布换永久远行强化
- 精英路线：第 5 段可能出现，胜利后从三张牌里挑一张
- 守夜防线：5×8 塔防，10 种植物、14 种融合配方（第 9 夜起可二次融合；24 种植物/融合体都有 4 帧待机动画）、融合图鉴与成就、13 种影子（含 3 个夜班 Boss：夜班车 / 锁门人 / 雾母；全部用 4 帧行走/呼吸动画）、每夜雾障地形与波次预览、9 种波间三选一补给、铲子半价回收、每日夜班词条 16 条（可花天赋重摇）、无尽夜晚；守夜天赋永久成长；第 16 夜起进入深雾（每晚叠一条难度词条，奖励 ×1.5）；第 5/10/15 夜与深雾第 20/25/30 夜有服务端签发的编号纪念戳；守夜档案记录最近 20 场；最远夜数会出现在镇口排行；奖励回流邮票 / 墨点 / 材料
- 材料订单：部分柜台来信交付时消耗纸 / 蜡 / 布，部分完成后留下材料
- 镇口：查看邮差榜、互寄预设明信片（12 种文案，12 张独立 AI 插画）；8 位 NPC 邮差各有 5 条回信与每日来信，配 AI 半身像并会眨眼；未登录也能看到 8 位邮差
- 好友：6 位好友码、申请/接受、好友列表、串门档案、好友明信片
- 明信片收藏：四套明信片（镇口 / 星港 / 雾湖 / 雨夜），服务端编号（#1/200），每套和全收集都有奖励；邮册/镇口/书写页显示 AI 插画；月光树和 10 枚纪念徽章也有独立原画
- 逐帧动画：`tools/sprite_sheet.py` 把生成的 2×2/3×3 sprite sheet 切帧对齐，镇口蜗牛吉祥物已用 4 帧 `steps()` 播放
- 后院菜地：9 种作物（含 15/25/35 分钟的露水草 / 扣子菇 / 星苔和稀有种子，全部有 AI 图标与幼苗/成熟两阶段图）、选种、浇水、收菜、扩地、每日柜台订单；作物图鉴 + 最近来访；好友可偷菜或帮浇水，都会留下纸条
- 社交日常：NPC 每日来信、好友串门留访客邮戳
- 玩法离线优先：断网也能玩，登录后可选云同步
- 架构边界见 [`docs/architecture.md`](docs/architecture.md)

## 前端

```bash
nvm use                 # .nvmrc = 24
npm install
npm run dev             # http://127.0.0.1:5173/
```

生产构建与本地预览：

```bash
npm run build           # 输出 dist/
python3 serve.py 17321  # 只服务 dist/，带 CSP 和 ETag
```

房间交互 QA（需要本机 Chrome 和本地后端在跑）：

```bash
npm run qa
```

QA 钩子只在 `127.0.0.1/localhost` 构建暴露；线上不包含作弊入口。

`npm run qa:recovery` 验证本地存档损坏时的云端恢复；`npm run qa:multitab` 验证多标签页存档同步；`npm run qa:a11y` 在 320/390px 检查弹窗关闭、守夜结算卡与键盘标签。详见 [`qa/README.md`](qa/README.md)。

单文件离线版（内联脚本、样式和图片）：

```bash
npm run standalone      # 生成 moss-post-office.html
```

## 后端

```bash
cd server
createdb moss_dev
MOSS_TEST_DATABASE_URL=postgres://localhost/moss_test cargo test
MOSS_BIND=127.0.0.1:17322 MOSS_DATABASE_URL=postgres://localhost/moss_dev cargo run
```

| 接口 | 作用 |
| --- | --- |
| `POST /v1/auth/register` | 注册；可带 `save`，首次注册原子写入 revision 1 |
| `POST /v1/auth/challenge` | 取一次性登录 nonce |
| `POST /v1/auth/login` | 挑战应答登录，返回 30 天会话 token |
| `POST /v1/auth/logout` | 注销当前会话 |
| `GET /v1/me` | 当前用户和存档 revision |
| `GET/PUT /v1/save` | 云存档，`base_revision` 冲突检测 |
| `POST /v1/events` | 批量事件上报（平衡/留存） |

服务端不跑游戏循环，也不认识卡牌/订单/月光树。线上由 `serve.py` 把 `/api/*` 反代到 `127.0.0.1:17322`，所以页面和接口同源，不需要新开公网端口。

当前只能走 HTTP，认证做了妥协：密码不离开浏览器，登录用一次性 nonce + HMAC 挑战应答；但 Bearer token 仍可能被窃听，主动中间人也能改页面。详见 `docs/architecture.md` 的威胁模型。

详见 [`server/README.md`](server/README.md)。

## 目录

```
web/                    Vite 前端
  index.html
  src/main.js           游戏逻辑与 UI
  src/cloud.js          账号/云存档网络层
  src/styles.css
  public/assets/        图片、PixiJS
server/                 Rust 同步服务
  src/api/              路由处理器
  src/auth/             token、HMAC、用户名归一化
  src/db/               schema 与查询
  src/config.rs
docs/architecture.md    分层与边界
dist/                   构建产物（git 忽略）
assets_gen/             美术生成清单与产物
serve.py                生产静态服务器
build_standalone.py     单文件打包
```

## 代码同步

GitHub 私有仓库：<https://github.com/Ye-Yu-Mo/moss-post-office>。

```bash
git add -A
git commit -m "describe the change"
git push
```

CI：Rust 测试（`.github/workflows/server-ci.yml`）和前端构建（`.github/workflows/web-ci.yml`）。
