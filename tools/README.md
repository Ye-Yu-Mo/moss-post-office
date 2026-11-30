# 素材生成与逐帧动画

## 生图：choose_love 的 gpt-image-2 管线（当前可用）

nano-banana/Gemini 的免费额度为 0；本项目改用 `~/Documents/choose_love` 里的脚本，模型是 **gpt-image-2**。

```bash
cd ~/Documents/choose_love
python3 tools/gen_images.py --manifest /tmp/prompts.json --out /tmp/art --jobs 3
```

manifest 是数组，每项：

```json
{ "name": "postcard-hello", "size": "1536x1024", "prompt": "..." }
```

可选字段：`background: "transparent"`、`output_format: "png"`、`quality`、`model`。
脚本使用环境变量 `ANTHROPIC_AUTH_TOKEN`，通过本机 `127.0.0.1:7890` 代理请求
`https://llm-proxy.ftai.chat/v1/images/generations`。不要把 token 写进仓库或打印出来。

参考图改图（表情、姿势、局部）用 `tools/gen_edits.py`：manifest 里给 `ref` 本地图片路径，
默认输出透明底，适合立绘差分。实测只改“闭眼”这类小变化时模型可能几乎不改，建议：
写清“双眼完全闭上、没有瞳孔高光、其余完全一致”，一次生成 2–3 张再挑。

## 逐帧动画：一次生成 sprite sheet，再切帧对齐

单张图无法直接变成动画。可靠做法是让模型在**一张图里画多帧**，再用脚本切分：

1. 生成 2×2 或 3×3 的 sprite sheet，透明底，明确写“每个格子同样大小、角色同样比例和朝向、
   格子之间留空、不要文字/网格线/编号”。4–8 帧最稳；帧数越多越容易走形。
2. 切帧、去透明边缘彩边、按 alpha 包围盒裁剪、统一缩放和基线：

```bash
python3 tools/sprite_sheet.py \
  --input /tmp/snail_walk_sheet.png --cols 2 --rows 2 \
  --out web/public/assets/snail-walk.webp --cell 220 --preview /tmp/preview.png
```

3. 用 CSS `steps()` 播放横向帧条（参考 `styles.css` 的 `.town-mascot`）：

```css
.mascot {
  background: url(/assets/snail-walk.webp) 0 50% / 400% 100% no-repeat;
  animation: walk 1.6s steps(4) infinite;
}
@keyframes walk { from { background-position: 0% 50%; } to { background-position: 100% 50%; } }
```

`prefers-reduced-motion` 下停在第 1 帧。

## 使用边界

- 角色动作：sprite sheet + 切帧最稳；适合走路/待机/挥手/攻击。
- 表情差分：`gen_edits.py` 参考图；需要多张挑选，不要指望一次成功。
- 场景/CG 动画：优先 2–3 张关键帧 + CSS/Pixi 视差、淡入淡出、粒子，比全逐帧省得多。
- 所有素材必须是 AI 生成的栅格图；不要手写 SVG。


## 已生成的动画包

- `web/public/assets/snail-walk.webp`：镇口 4 帧蜗牛吉祥物。
- `web/public/assets/enemy-*.webp`：13 种守夜影子的 4 帧 sheet（雾团/湿信/墨鬼/夜蛾/分裂墨团/鼓手/夜鼠/夜班车/灯萤/湿毯/墨母/锁门人/雾母），在战斗里用 `steps()` 播放。

- `web/public/assets/tower-*.webp`：10 种植物 + 14 种融合体的 4 帧待机动画，战斗里用 `steps()` 播放。
- `web/public/assets/crop-*.webp`：9 种后院作物的库存图标。
- `web/public/assets/medal-*.webp`：4 枚明信片套徽章 + 6 枚守夜纪念戳；`moon-tree.webp`：月光树横幅。
- `web/public/assets/crop-sprout-*.webp`：9 种作物的幼苗阶段图，菜地未成熟时显示。
- `web/public/assets/card-*.webp`：20 张远行邮差牌卡面。
- `web/public/assets/scene-{sunny,windy,rainy}.webp`：天气场景；薄雾用 scene-rabbit，黄昏用 scene-dusk。
- `web/public/assets/prep-*.webp` / `relic-*.webp`：3 种行前准备与 3 件遗物图标。
- `web/public/assets/blink-*.webp`：8 位 NPC 的睁眼/闭眼两帧条，镇口卡片用 7 秒循环眨眼。
- `web/public/assets/cat-walk.webp`：橘猫邮差 4 帧走路条，在邮局窗口场景底部横穿。
- `web/public/assets/bike-rider.webp`：骑车邮差 4 帧蹬车条，在邮路横幅上来回穿过。
- `web/public/assets/birds-flap.webp`：燕子 4 帧振翅条，在镇口横幅上空横飞。
- `web/public/assets/letter-flit.webp`：信封 4 帧振翅条，完美盖戳时从柜台飞起。
- `web/public/assets/paper-plane.webp`：纸飞机 4 帧滑翔条，在邮路横幅上方飘过。
- `web/public/assets/set-*.webp`：四套明信片拼贴（两张卡面 + 两枚 NPC 圆章），由 `tools/compose_sets.py` 合成。
- `web/public/assets/night-cat.webp`：提灯黑猫 4 帧走路条，在守夜横幅底部踱步。
- `web/public/assets/moth-flit.webp`：月蛾 4 帧振翅条，在守夜横幅上飘来飘去。
- `web/public/assets/boss-rage.webp`：Boss 狂暴光环 4 帧，Boss 血量低于 35% 时在脚下旋转。
- `web/public/assets/scene-foliage.webp`：邮局窗口前景蕨草 2 帧条（两组横幅上下排列后裁成两条等宽帧），在场景底部轻轻摇摆。

宽幅前景（比如蕨草）不适合用方形 `sprite_sheet.py`。做法是让模型在一张图里画上下两条横幅，
用 alpha 包围盒各裁一条、缩放到相同宽度、底部对齐，再拼成 `宽×2` 的横向条；播放用
`background-size: 200% 100%` + `steps(1, end)` 在两个姿势间切换。

## 白底 sheet 的抠图

gpt-image-2 偶尔无视 `background: "transparent"`，给出带纸纹的浅白底（如橘猫那张）。
这种 sheet 直接切帧会留下白色方块。可以在切帧前做一次“从边缘泛洪去白”：

```python
from PIL import Image, ImageDraw
import numpy as np

src = Image.open("sheet.png").convert("RGBA")
arr = np.asarray(src).copy()
near_white = arr[:, :, :3].astype(np.int16).min(axis=2) >= 234
mask = Image.fromarray((near_white * 255).astype("uint8"), "L")
pad = Image.new("L", (mask.width + 2, mask.height + 2), 255)
pad.paste(mask, (1, 1))
ImageDraw.floodfill(pad, (0, 0), 128)  # 只去掉和画布边缘相连的白底
bg = np.asarray(pad)[1:-1, 1:-1] == 128
arr[bg, 3] = 0
arr[bg, 0:3] = 0
Image.fromarray(arr, "RGBA").save("sheet_keyed.png")
```

角色内部的眼白、信纸不会被误删（它们和边缘不连通）。之后再跑 `sprite_sheet.py`。
