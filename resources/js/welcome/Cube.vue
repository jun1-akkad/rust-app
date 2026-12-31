<script setup lang="ts">
import { computed } from 'vue';

type Point = [number, number];

const CUBE_DEPTH: Point = [0.45, -0.35];

const props = defineProps<{
    x: number;
    y: number;
    side: number;
    fills: { top: string; front: string; side: string };
    highlight?: string;
}>();

function cubeFaces(x: number, y: number, side: number) {
    const half = side / 2;
    const [dx, dy] = [CUBE_DEPTH[0] * side, CUBE_DEPTH[1] * side];
    const left = x - half;
    const right = x + half;
    const top = y - half;
    const bottom = y + half;
    const toPoints = (...corners: Point[]) => corners.map(([cx, cy]) => `${cx},${cy}`).join(' ');

    return {
        ridge: toPoints([left, top], [right, top], [right + dx, top + dy]),
        front: toPoints([left, top], [right, top], [right, bottom], [left, bottom]),
        top: toPoints([left, top], [left + dx, top + dy], [right + dx, top + dy], [right, top]),
        side: toPoints([right, top], [right + dx, top + dy], [right + dx, bottom + dy], [right, bottom]),
    };
}

const faces = computed(() => cubeFaces(props.x, props.y, props.side));
</script>

<template>
    <polygon :points="faces.side" :fill="fills.side" />
    <polygon :points="faces.top" :fill="fills.top" />
    <polygon :points="faces.front" :fill="fills.front" />
    <polyline
        v-if="highlight"
        :points="faces.ridge"
        fill="none"
        :stroke="highlight"
        stroke-opacity="0.5"
        stroke-width="0.75"
        stroke-linejoin="round"
        stroke-linecap="round"
    />
</template>
