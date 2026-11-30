use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    api::{auth::require_user, now},
    error::ApiError,
    AppState,
};

const MAX_POSTCARDS_PER_DAY: i64 = 5;

const USER_TEMPLATES: &[(&str, &str)] = &[
    ("hello", "今天邮局门口的苔藓又绿了一点。"),
    ("weather", "雾湖今天很轻，信都顺利上路了。"),
    ("route", "替你留意了星港的夜班车，没有晚点。"),
    ("star", "月亮出来的时候，替你把最后一张邮票盖好了。"),
    ("quiet", "今天邮局很安静，只有翻信纸的声音。"),
    ("tea", "泡了一杯苔藓茶，替你留了一口。"),
    ("stamp", "新到一版邮票，图案是小蜗牛。"),
    ("rain", "雨点敲在窗上，像有人在轻轻敲门。"),
    ("moon", "月亮把邮局照得很亮，今晚不用点灯。"),
    ("garden", "后院的信叶长高了，替你浇过水。"),
    ("night", "夜班车经过镇口，我替你挥了挥手。"),
    ("thanks", "谢谢你上次的回信，我把它夹在邮册里。"),
];

const BOT_REPLIES: &[(&str, [&str; 5])] = &[
    (
        "b_moss",
        [
            "今天把信送到山那边，回来时鞋底沾了一路苔藓。",
            "镇口的灯我留着，你的信什么时候到都看得见。",
            "下雨了，我把你的信放在最上面，怕它淋湿。",
            "今天邮局很安静，只有你的一封信在风里响。",
            "苔藓又厚了一点，踩上去像给路铺了层软垫。",
        ],
    ),
    (
        "b_snail",
        [
            "我走得慢，但你的信是今天第一封到的。",
            "背上邮袋有点重，不过想到你在等，就不觉得了。",
            "路上遇到一只迷路的瓢虫，我们分了一块饼干。",
            "今天的露水很好喝，信纸也带着一点草味。",
            "别催我呀，我把你的信贴在壳最暖的那一面。",
        ],
    ),
    (
        "b_plane",
        [
            "风把我吹偏了两条街，信还是落在你窗台。",
            "今天飞得特别高，能看见雾湖那边的月亮。",
            "我在云里翻了个跟头，信角折了一点，别介意。",
            "顺风的时候，我会把你的话多带一程。",
            "降落在邮局屋顶时，苔藓接住了我。",
        ],
    ),
    (
        "b_night",
        [
            "星港的站牌上挂着一弯月亮，我替你多看了两眼。",
            "夜班车没有晚点，信和星星一起到了。",
            "路很暗，但每一封信都认得回家的灯。",
            "我在车里留了一个靠窗的座位，下次带你走。",
            "天亮前最后一站，把你的信放在门垫上。",
        ],
    ),
    (
        "b_mushroom",
        [
            "信封上别了一朵小蘑菇，晒干以后像一枚邮票。",
            "今天邮筒吃得太饱，我替它揉了揉肚子。",
            "雨天最适合寄信，纸会记得潮气。",
            "我把你的信压在蘑菇伞下，一点雨都没沾。",
            "镇口的猫又来蹭邮袋，掉了一路毛。",
        ],
    ),
    (
        "b_box",
        [
            "今天吞了 17 封信，打了一个很响的嗝。",
            "我的旗子升起来了，说明有你的信。",
            "有个孩子往我嘴里塞了一朵花，我留着。",
            "雨把我洗得很亮，路过的人都多看我一眼。",
            "别担心，你的信在我肚子里最干燥的角落。",
        ],
    ),
    (
        "b_star",
        [
            "从星港带回来一点冷风，夹在信里给你。",
            "星图上有你的名字，很小，但一直在闪。",
            "远方的邮局用月亮当印章，我学了一招。",
            "这封信走了很久，但星星没有催我。",
            "下次带你看星港的早班船，它们像纸做的。",
        ],
    ),
    (
        "b_boat",
        [
            "湖上的雾太大，我把信举高一点，让月亮先看。",
            "船桨打碎了一片月光，信却一点没湿。",
            "今天湖面很轻，我把灯留在渡口了。",
            "有位乘客没说话，只让我把信送慢一点。",
            "靠岸时，芦苇替我收了船票。",
        ],
    ),
];

fn reply_text(id: &str) -> Option<&'static str> {
    let rest = id.strip_prefix("reply_")?;
    let (bot, index) = rest.rsplit_once('_')?;
    let lines = BOT_REPLIES
        .iter()
        .find(|(bot_id, _)| *bot_id == bot)
        .map(|(_, lines)| lines)?;
    let index: usize = index.parse().ok()?;
    lines.get(index).copied()
}

fn reply_hash(text: &str) -> usize {
    text.bytes()
        .fold(0u64, |hash, byte| hash.wrapping_mul(31).wrapping_add(byte as u64))
        as usize
}

const BOT_TEMPLATES: &[(&str, &str)] = &[
    ("welcome", "欢迎来镇口。以后有信，可以往我这边寄。"),
    ("reply", "收到你的明信片了。回你一张，路上小心。"),
    ("daily_0", "今天的雾很轻。替你走过镇口，把灯留着了。"),
    ("daily_1", "星港的夜班车没有晚点，顺路带了一张邮票给你。"),
    ("daily_2", "湖面很安静，邮袋里多了一封没有署名的信。"),
    ("daily_3", "雨停了，屋檐下还滴着水。今天的信都送到了。"),
    ("daily_4", "今天把邮袋晒在窗台，里面翻出一片去年的叶子。"),
    ("daily_5", "镇口的猫跟着我走了半条街，最后在邮局门口睡着了。"),
    ("daily_6", "替你留意了雾湖的船期，最近一班是明天早上。"),
    ("daily_7", "今天的邮票有点难撕，我慢一点盖，盖得很正。"),
    ("daily_8", "星港的风把信吹得哗哗响，像在替谁念信。"),
    ("daily_9", "后院的新芽冒出来了，我替你记了一笔。"),
    ("daily_10", "月亮很圆，邮局的灯只开了一盏。"),
    ("daily_11", "今天没有急件，我把每封信都多压了一遍。"),
    (
        "steal_note",
        "我来你的后院偷了一把菜。下次给你留一张明信片。",
    ),
];

fn template_text(id: &str) -> Option<&'static str> {
    USER_TEMPLATES
        .iter()
        .chain(BOT_TEMPLATES.iter())
        .find(|(template_id, _)| *template_id == id)
        .map(|(_, text)| *text)
        .or_else(|| reply_text(id))
}

fn is_user_template(id: &str) -> bool {
    USER_TEMPLATES
        .iter()
        .any(|(template_id, _)| *template_id == id)
}

fn bot_gift(bot_id: &str) -> (String, i64) {
    let hash: i64 = bot_id
        .bytes()
        .fold(0i64, |value, byte| {
            value.wrapping_mul(31).wrapping_add(byte as i64)
        })
        .abs();
    match hash % 4 {
        0 => ("paper".into(), 1),
        1 => ("wax".into(), 1),
        2 => ("cloth".into(), 1),
        _ => ("ink".into(), 2),
    }
}

#[derive(Serialize)]
pub struct SquarePlayer {
    pub id: String,
    pub name: String,
    pub bio: String,
    pub total_stamps: i64,
    pub expedition_wins: i64,
    pub night_best: i64,
    pub last_active: i64,
    pub kind: &'static str,
}

#[derive(Serialize)]
pub struct SquareResponse {
    pub players: Vec<SquarePlayer>,
}

pub async fn square(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<SquareResponse>, ApiError> {
    let _context = require_user(&state, &headers).await?;
    let (users, bots) = state.db.list_square(now()).await?;
    let mut players = Vec::with_capacity(users.len() + bots.len());
    for user in users {
        players.push(SquarePlayer {
            id: user.id,
            name: user.username,
            bio: String::new(),
            total_stamps: user.total_stamps,
            expedition_wins: user.expedition_wins,
            night_best: user.night_best,
            last_active: user.last_active,
            kind: "user",
        });
    }
    for bot in bots {
        players.push(SquarePlayer {
            id: bot.id,
            name: format!("{} · {}", bot.name, bot.title),
            bio: bot.bio,
            total_stamps: bot.total_stamps,
            expedition_wins: bot.expedition_wins,
            night_best: bot.night_best,
            last_active: bot.last_active,
            kind: "bot",
        });
    }
    players.sort_by(|left, right| {
        right
            .total_stamps
            .cmp(&left.total_stamps)
            .then(right.last_active.cmp(&left.last_active))
    });
    Ok(Json(SquareResponse { players }))
}

#[derive(Serialize)]
pub struct PostcardView {
    pub id: i64,
    pub sender_id: String,
    pub sender: String,
    pub sender_kind: String,
    pub template: String,
    pub text: String,
    pub gift_kind: Option<String>,
    pub gift_amount: i64,
    pub created_at: i64,
    pub claimed: bool,
}

#[derive(Serialize)]
pub struct PostcardsResponse {
    pub cards: Vec<PostcardView>,
}

pub async fn postcards(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<PostcardsResponse>, ApiError> {
    let context = require_user(&state, &headers).await?;
    let created_at = now();
    state
        .db
        .ensure_welcome_postcard(context.user.id.clone(), created_at)
        .await?;
    state
        .db
        .ensure_daily_postcard(context.user.id.clone(), created_at)
        .await?;
    let cards = state
        .db
        .list_postcards(context.user.id, created_at)
        .await?
        .into_iter()
        .map(|card| PostcardView {
            id: card.id,
            sender_id: card.sender_id,
            sender: card.sender_name,
            sender_kind: card.sender_kind,
            template: card.template.clone(),
            text: template_text(&card.template)
                .unwrap_or("一封从雾湖寄来的信。")
                .to_string(),
            gift_kind: card.gift_kind,
            gift_amount: card.gift_amount,
            created_at: card.created_at,
            claimed: card.claimed,
        })
        .collect();
    Ok(Json(PostcardsResponse { cards }))
}

#[derive(Deserialize)]
pub struct SendRequest {
    pub recipient_id: String,
    pub recipient_kind: String,
    pub template: String,
}

pub async fn send_postcard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<SendRequest>,
) -> Result<Json<Value>, ApiError> {
    let context = require_user(&state, &headers).await?;
    let user_id = context.user.id.clone();
    let user_name = context.user.username.clone();
    let template = request.template.trim();
    if !is_user_template(template) {
        return Err(ApiError::BadRequest("unknown postcard template"));
    }
    let recipient_id = request.recipient_id.trim().to_string();
    if recipient_id.is_empty() || recipient_id.len() > 64 || recipient_id == user_id {
        return Err(ApiError::BadRequest("invalid recipient"));
    }

    let created_at = now();
    let (recipient_kind, cards, reply) = match request.recipient_kind.as_str() {
        "user" => {
            if !state.db.user_exists(recipient_id.clone()).await? {
                return Err(ApiError::NotFound("recipient"));
            }
            (
                "user",
                vec![crate::db::NewPostcard {
                    sender_id: user_id.clone(),
                    sender_name: user_name.clone(),
                    sender_kind: "user".into(),
                    recipient_id,
                    template: template.into(),
                    gift_kind: None,
                    gift_amount: 0,
                    created_at,
                    arrives_at: created_at,
                }],
                false,
            )
        }
        "bot" => {
            let Some(bot) = state.db.bot_by_id(recipient_id.clone()).await? else {
                return Err(ApiError::NotFound("bot"));
            };
            let (gift_kind, gift_amount) = bot_gift(&bot.id);
            let variant = reply_hash(&format!(
                "{}:{}:{}",
                context.user.id,
                bot.id,
                created_at / 86_400
            )) % 5;
            let reply_template = format!("reply_{}_{}", bot.id, variant);
            (
                "bot",
                vec![crate::db::NewPostcard {
                    sender_id: bot.id,
                    sender_name: bot.name,
                    sender_kind: "bot".into(),
                    recipient_id: user_id.clone(),
                    template: reply_template,
                    gift_kind: Some(gift_kind),
                    gift_amount,
                    created_at,
                    arrives_at: created_at,
                }],
                true,
            )
        }
        _ => return Err(ApiError::BadRequest("invalid recipient_kind")),
    };

    let sent = state
        .db
        .send_postcards_with_limit(
            user_id,
            recipient_kind.into(),
            cards,
            MAX_POSTCARDS_PER_DAY,
            created_at - 86_400,
            created_at,
        )
        .await?;
    if !sent {
        return Err(ApiError::BadRequest("daily postcard limit reached"));
    }
    Ok(Json(json!({ "ok": true, "reply": reply })))
}

pub async fn claim_postcard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(postcard_id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    let context = require_user(&state, &headers).await?;
    let claimed_at = now();
    let claimed = state
        .db
        .claim_postcard(context.user.id.clone(), postcard_id, claimed_at)
        .await?;
    match claimed {
        Some(claim) => {
            let mut collectibles = Vec::new();
            if claim.sender_kind == "bot" && claim.gift_kind.is_some() {
                collectibles = state
                    .db
                    .mint_postcard_collectibles(context.user.id, claim.sender_id, claimed_at)
                    .await?;
            }
            Ok(Json(json!({
                "ok": true,
                "gift_kind": claim.gift_kind,
                "gift_amount": claim.gift_amount,
                "collectibles": collectibles
            })))
        }
        None => Err(ApiError::NotFound("postcard")),
    }
}

pub async fn collectibles(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::db::Collectible>>, ApiError> {
    let context = require_user(&state, &headers).await?;
    let items = state.db.list_collectibles(context.user.id).await?;
    Ok(Json(items))
}
