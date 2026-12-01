<template>
  <div v-if="snapshot" class="exp-prep">
    <p class="exp-lead">行前准备 · 可选</p>
    <p class="account-hint">不带材料也能出发。材料是远行成功后带回来的，一次准备整趟有效。</p>
    <div class="exp-choices exp-prep-grid">
      <button
        v-for="item in snapshot.items"
        :key="item.id"
        class="exp-choice"
        :class="{ 'is-selected': item.selected }"
        type="button"
        :disabled="item.disabled"
        @click.stop="$emit('toggle', item.id)"
      >
        <img v-if="item.image" class="exp-choice-icon" :src="item.image" alt="" loading="lazy" decoding="async">
        <b>{{ item.name }} · {{ item.materialName }} {{ item.cost }}</b>
        <span>{{ item.note }}</span>
      </button>
    </div>
    <p class="exp-hint">现有材料：{{ snapshot.summary }}</p>
    <div class="exp-result-actions">
      <button class="exp-primary" type="button" @click.stop="$emit('start')">
        {{ snapshot.count ? `带着 ${snapshot.count} 样出发` : "轻装出发" }}
      </button>
      <button v-if="snapshot.count" class="exp-secondary" type="button" @click.stop="$emit('skip')">空手出发</button>
    </div>
  </div>
</template>

<script setup>
import { computed } from "vue";
import { expeditionPrepStore } from "./expeditionPrepStore.js";

defineEmits(["toggle", "start", "skip"]);
const snapshot = computed(() => expeditionPrepStore.snapshot);
</script>
