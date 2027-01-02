<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

type User = {
    id: number;
    name: string;
};

const props = defineProps<{
    user: User;
    name: string;
}>();

const userObj = computed(() => JSON.stringify(props.user));
</script>

<template>
    <Head title="Member" />

    <main class="mx-auto min-h-screen max-w-xl bg-white px-4 py-10">
        <h1 class="text-2xl font-bold text-neutral-900">Member</h1>

        <p class="mt-4 text-sm text-neutral-600">
            ユーザー情報をオブジェクトとして取得。{{ user.id }} : {{ user.name }}
        </p>
        <p class="mt-4 text-sm text-neutral-600">ユーザー名だけをパラメータとして取得。{{ name }}</p>
        <p class="mt-4 text-sm text-neutral-600">{{ userObj }}</p>
    </main>
</template>
