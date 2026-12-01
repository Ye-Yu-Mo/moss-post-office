<template>
  <div v-if="snapshot" class="exp-shell">
    <p class="sr-only" aria-live="polite">{{ liveText }}</p>
    <div class="exp-head">
      <span class="exp-stat"><small>信件</small><b class="exp-hearts" :aria-label="`信件 ${snapshot.letters}`">{{ snapshot.hearts }}</b></span>
      <span class="exp-stat"><small>干粮</small><b>{{ snapshot.supplies }}</b></span>
      <span class="exp-stat"><small>背囊</small><b>{{ snapshot.deckCount }} 张</b></span>
      <span class="exp-stat exp-loot"><small>路上的邮袋</small><b>+{{ snapshot.lootStamps }} 邮票 · +{{ snapshot.lootInk }} 墨点</b></span>
    </div>
    <div
      v-if="snapshot.route.length"
      class="exp-map"
      role="img"
      :aria-label="`远行路线，第 ${snapshot.stage} 段，共 6 段。${snapshot.options.length ? `本段可选：${snapshot.options.map((option) => option.title).join('、')}` : '已进入遭遇'}`"
    >
      <div
        v-for="stage in snapshot.route"
        :key="stage.stage"
        class="exp-map-stage"
        :class="{ 'is-active': stage.active, 'is-done': stage.done }"
      >
        <span class="exp-map-num">{{ stage.stage }}</span>
        <span class="exp-map-nodes">
          <span
            v-for="(node, index) in stage.nodes"
            :key="index"
            class="exp-map-node"
            :class="node.className"
            :title="node.title"
            aria-hidden="true"
          >{{ node.glyph }}</span>
        </span>
      </div>
    </div>
    <div v-else class="exp-progress" :aria-label="`第 ${snapshot.stage} 段，共 6 段`">
      <span
        v-for="pip in snapshot.pips"
        :key="pip.stage"
        class="exp-pip"
        :class="pip.className"
        aria-hidden="true"
      >{{ pip.stage }}</span>
    </div>

    <div class="exp-stage" ref="stageRef" tabindex="-1">
      <template v-if="snapshot.result">
        <div class="exp-result" :class="snapshot.result.success ? 'is-win' : 'is-lose'">
          <span class="exp-tag">{{ snapshot.result.tag }}</span>
          <h4>{{ snapshot.result.title }}</h4>
          <p>{{ snapshot.result.rewardText }}</p>
          <p>{{ snapshot.result.summary }}</p>
          <p v-if="snapshot.result.unlockedText" class="exp-unlock">{{ snapshot.result.unlockedText }}</p>
          <p class="exp-meta">{{ snapshot.result.metaText }}</p>
          <div v-if="snapshot.result.rewards.length && !snapshot.result.picked" class="exp-rewards">
            <p class="exp-lead">选一样带回邮局</p>
            <div class="exp-choices">
              <button
                v-for="(reward, index) in snapshot.result.rewards"
                :key="index"
                class="exp-choice exp-reward"
                type="button"
                @click="handlers.onClaimReward(index)"
              >
                <b>{{ reward.name }}</b>
                <span>{{ reward.desc }}</span>
              </button>
            </div>
          </div>
          <p v-if="snapshot.result.picked" class="exp-reward-picked">已收下「{{ snapshot.result.rewardName }}」。</p>
          <p v-if="snapshot.result.rewards.length && !snapshot.result.picked" class="exp-hint">
            先选一样，再决定下一趟。
          </p>
          <div v-else class="exp-result-actions">
            <button class="exp-primary" type="button" @click="handlers.onRestart">再来一趟</button>
            <button class="exp-secondary" type="button" @click="handlers.onFinish">回到邮局</button>
          </div>
        </div>
      </template>

      <template v-else-if="snapshot.cardChoice">
        <div class="exp-encounter">
          <span class="exp-tag">{{ snapshot.cardChoice.tag }}</span>
          <h4>{{ snapshot.cardChoice.title }}</h4>
          <p>{{ snapshot.cardChoice.desc }}</p>
          <div class="exp-hand exp-card-choice">
            <button
              v-for="(card, index) in snapshot.cardChoice.cards"
              :key="index"
              class="exp-card"
              type="button"
              @click="handlers.onPickCard(index)"
            >
              <img v-if="card.image" class="exp-card-art" :src="card.image" alt="" loading="lazy" decoding="async">
              <span class="exp-card-name">{{ card.name }}</span>
              <small>{{ card.desc }}</small>
              <b aria-hidden="true">{{ card.upgrade ? "+1" : card.power ? `-${card.power}` : "辅" }}</b>
            </button>
          </div>
          <p class="exp-hint">{{ snapshot.cardChoice.hint }}</p>
        </div>
      </template>

      <template v-else-if="!snapshot.current">
        <p class="exp-lead">第 {{ snapshot.stage }} 段 · 选一条路</p>
        <div class="exp-options">
          <button
            v-for="(option, index) in snapshot.options"
            :key="index"
            class="exp-option"
            type="button"
            @click="handlers.onOption(index)"
          >
            <span class="exp-tag">{{ option.tag }}</span>
            <b>{{ option.title }}</b>
            <p>{{ option.desc }}</p>
            <small>{{ option.note }}</small>
          </button>
        </div>
      </template>

      <template v-else-if="snapshot.current.kind === 'camp'">
        <div class="exp-encounter">
          <span class="exp-tag">营地</span>
          <h4>路边营地</h4>
          <p>火升起来了。你可以在天亮前做一件事。</p>
          <div class="exp-choices">
            <button class="exp-choice" type="button" :disabled="snapshot.camp.healDisabled" @click="handlers.onCamp('heal')">
              <b>补 2 封信</b><span>信件 {{ snapshot.camp.letters }} / {{ snapshot.camp.maxLetters }}{{ snapshot.camp.healDisabled ? " · 已经满了" : "" }}</span>
            </button>
            <button class="exp-choice" type="button" :disabled="snapshot.camp.supplyDisabled" @click="handlers.onCamp('supply')">
              <b>补 2 份干粮</b><span>干粮 {{ snapshot.camp.supplies }}{{ snapshot.camp.supplyDisabled ? " · 背不动了" : "" }}</span>
            </button>
            <button class="exp-choice" type="button" @click="handlers.onCamp('card')">
              <b>往背囊里塞 1 张牌</b><span>从三张里挑一张</span>
            </button>
            <button class="exp-choice" type="button" :disabled="snapshot.camp.upgradeDisabled" @click="handlers.onCamp('upgrade')">
              <b>改良一张牌</b>
              <span>{{ snapshot.camp.upgradeDisabled ? "没有可改良的牌" : "这一趟同名牌效果 +1" }}</span>
            </button>
          </div>
        </div>
      </template>

      <template v-else-if="snapshot.current.kind === 'trade'">
        <div class="exp-encounter">
          <span class="exp-tag">集市</span>
          <h4>湖边集市</h4>
          <p>货郎把布摊开：“只换不卖。换完你就得赶路了。”</p>
          <div class="exp-choices">
            <button class="exp-choice" type="button" :disabled="snapshot.trade.supplyDisabled" @click="handlers.onTrade('supply')">
              <b>80 邮票 → 2 份干粮</b><span>{{ snapshot.trade.supplyDisabled ? "邮票不够" : `干粮 ${snapshot.trade.supplies} / 9` }}</span>
            </button>
            <button class="exp-choice" type="button" :disabled="snapshot.trade.cardDisabled" @click="handlers.onTrade('card')">
              <b>20 墨点 → 本趟三选一</b><span>{{ snapshot.trade.cardDisabled ? "墨点不够" : `现有 ${snapshot.trade.ink} 墨点` }}</span>
            </button>
            <button class="exp-choice" type="button" @click="handlers.onTrade('leave')">
              <b>不换了</b><span>继续赶路</span>
            </button>
          </div>
        </div>
      </template>

      <template v-else-if="snapshot.current.kind === 'event'">
        <div class="exp-encounter">
          <span class="exp-tag">路遇</span>
          <h4>{{ snapshot.event.title }}</h4>
          <p>{{ snapshot.event.text }}</p>
          <div class="exp-choices">
            <button
              v-for="(choice, index) in snapshot.event.choices"
              :key="index"
              class="exp-choice"
              type="button"
              :disabled="choice.disabled"
              @click="handlers.onEvent(index)"
            >
              <b>{{ choice.label }}</b>
              <span>{{ choice.note }}</span>
            </button>
          </div>
        </div>
      </template>

      <template v-else-if="snapshot.battle">
        <div class="exp-encounter exp-battle" ref="battleRef" tabindex="-1">
          <div class="exp-enemy">
            <span
              class="exp-enemy-art"
              :class="{ 'is-hit': damageFlash }"
              :style="{ backgroundImage: `url(${enemyArt})` }"
              aria-hidden="true"
            ></span>
            <div class="exp-enemy-body">
              <div class="exp-battle-head">
                <div>
                  <span class="exp-tag">{{ snapshot.current.tag }}</span>
                  <h4>{{ snapshot.current.title }}</h4>
                </div>
                <span class="exp-intent" :class="{ 'is-pulsing': intentPulse }">下一击 -{{ snapshot.battle.intentAmount }} 信</span>
              </div>
              <p>{{ snapshot.current.desc }}</p>
              <div
                class="exp-enemy-hp"
                role="img"
                :aria-label="`雾还剩 ${snapshot.battle.enemyHp} / ${snapshot.battle.enemyMax}`"
              >
                <i :style="{ width: snapshot.battle.percent + '%' }"></i>
              </div>
            </div>
            <span v-if="damageFlash" :key="hitPulse" class="exp-damage-float" aria-hidden="true">-{{ lastDamage }}</span>
          </div>
          <div class="exp-battle-bar">
            <span class="exp-hearts" :class="{ 'is-hurt': heartShake }" :aria-label="`信件 ${snapshot.letters}`">{{ snapshot.hearts }}</span>
            <span class="exp-energy" role="img" :aria-label="`灯油 ${snapshot.battle.energy} / ${snapshot.battle.energyMax}`">
              <i v-for="n in snapshot.battle.energyMax" :key="n" :class="{ 'is-lit': n <= snapshot.battle.energy }"></i>
            </span>
            <span v-if="snapshot.battle.block" class="exp-block">护 {{ snapshot.battle.block }}</span>
            <span class="exp-turn">第 {{ snapshot.battle.turn }} 回合</span>
          </div>
          <div v-if="snapshot.hand.length" class="exp-hand">
            <button
              v-for="card in snapshot.hand"
              :key="card.index"
              class="exp-card"
              :class="{ 'is-match': card.match, 'is-playing': playingIndex === card.index }"
              type="button"
              :disabled="card.disabled"
              @click="playCard(card.index)"
            >
              <img v-if="card.image" class="exp-card-art" :src="card.image" alt="" loading="lazy" decoding="async">
              <span class="exp-card-name">{{ card.name }}<i v-if="card.upgraded" class="exp-plus" aria-hidden="true">+</i></span>
              <small>{{ card.desc }}</small>
              <b aria-hidden="true">{{ card.damage ? `-${card.damage}` : "辅" }}</b>
            </button>
          </div>
          <p v-else class="exp-empty">背囊空了。点「结束回合」硬撑过去。</p>
          <button class="exp-primary" type="button" :disabled="playingIndex >= 0 || playLock || ending" @click="endTurn">结束回合</button>
          <p class="exp-hint">{{ snapshot.battle.tip || "点牌出招，把雾打散就能前进。" }}</p>
          <details class="exp-rules">
            <summary>怎么打</summary>
            <p>每回合 3 点灯油，每张牌 1 点。点「结束回合」后雾会扑回来；「护」能挡住伤害。把雾打到 0 就过站。</p>
          </details>
        </div>
      </template>
    </div>

    <div class="exp-log">
      <span>手记</span>
      <ul>
        <li v-for="(line, index) in snapshot.log" :key="index">{{ line }}</li>
        <li v-if="!snapshot.log.length">路还很长。</li>
      </ul>
    </div>
    <div class="exp-foot">
      <button class="link-btn" type="button" @click="handlers.onClose">收起</button>
      <button v-if="!snapshot.result" class="link-btn exp-warn" type="button" @click="handlers.onAbandon">放弃这趟</button>
    </div>
    <div v-if="snapshot.confirmAbandon" class="exp-confirm">
      <p>放弃这趟会把邮袋留在路上，什么也带不回来。确定吗？</p>
      <div>
        <button class="link-btn exp-warn" type="button" @click="handlers.onAbandonConfirm">确认放弃</button>
        <button class="link-btn" type="button" @click="handlers.onAbandonCancel">再想想</button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { expeditionStore } from "./expeditionStore.js";

const props = defineProps({
  handlers: { type: Object, required: true }
});
const snapshot = computed(() => expeditionStore.snapshot);

const ENEMY_ART = {
  rain: "/assets/enemy-wetblanket.webp",
  night: "/assets/enemy-fog.webp",
  wind: "/assets/enemy-moth.webp",
  road: "/assets/enemy-rat.webp"
};

const enemyArt = computed(() => {
  const exp = snapshot.value;
  if (!exp || !exp.current) return "";
  if (exp.current.kind === "boss") return "/assets/enemy-fogmother.webp";
  if (exp.current.kind === "elite") return "/assets/enemy-locker.webp";
  return ENEMY_ART[exp.current.rawTag] || "/assets/enemy-fog.webp";
});

const stageRef = ref(null);
const battleRef = ref(null);
const liveText = ref("");
const screenKey = computed(() => {
  const s = snapshot.value;
  if (!s) return "";
  if (s.result) return `result-${s.result.success ? "win" : "lose"}-${s.result.picked}`;
  if (s.cardChoice) return `choice-${s.cardChoice.title}`;
  if (s.battle) return `battle-${s.stage}`;
  if (s.current) return `node-${s.stage}-${s.current.kind}-${s.current.title}`;
  return `route-${s.stage}`;
});

function focusMain() {
  const stage = stageRef.value;
  if (!stage) return;
  const target = stage.querySelector("button:not(:disabled)") || stage;
  target.focus({ preventScroll: true });
}

watch(screenKey, async () => {
  await nextTick();
  focusMain();
});

watch(
  () => [
    snapshot.value?.battle?.enemyHp,
    snapshot.value?.letters,
    snapshot.value?.battle?.turn,
    snapshot.value?.battle?.energy,
    snapshot.value?.result?.picked
  ],
  () => {
    const s = snapshot.value;
    if (!s) return;
    if (s.result) {
      liveText.value = s.result.picked
        ? `这一趟结束：${s.result.title}。`
        : `${s.result.title}。先选一样带回邮局。`;
    } else if (s.battle) {
      liveText.value = `雾还剩 ${s.battle.enemyHp} 点，信件 ${s.letters}，第 ${s.battle.turn} 回合，灯油 ${s.battle.energy}。`;
    }
  }
);

const lastDamage = ref(0);
const hitPulse = ref(0);
const damageFlash = ref(false);
const heartShake = ref(false);
const intentPulse = ref(false);
const playingIndex = ref(-1);
const playLock = ref(false);
const ending = ref(false);
const timers = [];

function pulse(flag, ms) {
  flag.value = true;
  timers.push(window.setTimeout(() => {
    flag.value = false;
  }, ms));
}

watch(
  () => snapshot.value?.battle?.enemyHp,
  (hp, previous) => {
    if (hp == null || previous == null || hp >= previous) return;
    lastDamage.value = previous - hp;
    hitPulse.value += 1;
    pulse(damageFlash, 380);
  }
);

watch(
  () => snapshot.value?.battle?.turn,
  (turn, previous) => {
    if (turn == null || previous == null || turn <= previous) return;
    pulse(intentPulse, 720);
  }
);

watch(
  () => snapshot.value?.letters,
  (letters, previous) => {
    if (letters == null || previous == null || letters >= previous) return;
    pulse(heartShake, 520);
  }
);

function playCard(index) {
  if (playingIndex.value >= 0 || playLock.value || ending.value) return;
  playingIndex.value = index;
  playLock.value = true;
  // Let the card lift before the state update removes it from the hand, and
  // keep the next card from sliding under a double click.
  timers.push(window.setTimeout(() => {
    playingIndex.value = -1;
    props.handlers.onPlayCard(index);
    nextTick(() => {
      if (battleRef.value) battleRef.value.focus({ preventScroll: true });
    });
  }, 110));
  timers.push(window.setTimeout(() => {
    playLock.value = false;
  }, 260));
}

function endTurn() {
  if (ending.value || playingIndex.value >= 0 || playLock.value) return;
  ending.value = true;
  props.handlers.onEndTurn();
  timers.push(window.setTimeout(() => {
    ending.value = false;
  }, 260));
}

onBeforeUnmount(() => {
  timers.forEach((timer) => window.clearTimeout(timer));
});
</script>
