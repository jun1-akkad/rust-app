<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed } from 'vue';

import Header from '../components/Header.vue';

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

    <div class="min-h-screen bg-white">
        <Header title="Member" />

        <main class="mx-auto max-w-xl px-4 py-10">
            <p class="text-sm text-neutral-600">
                ユーザー情報をオブジェクトとして取得。{{ user.id }} : {{ user.name }}
            </p>
            <p class="mt-4 text-sm text-neutral-600">ユーザー名だけをパラメータとして取得。{{ name }}</p>
            <p class="mt-4 text-sm text-neutral-600">{{ userObj }}</p>
        </main>
    </div>
</template>
