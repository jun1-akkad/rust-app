<script setup lang="ts">
import { Form, Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

type AuthUser = {
    id: number;
    name: string;
    email: string;
};

const page = usePage<{
    auth: {
        user: AuthUser | null;
    };
}>();

const user = computed(() => page.props.auth?.user ?? null);

defineProps<{
    title: string;
}>();
</script>

<template>
    <header class="border-b border-neutral-200 bg-white">
        <div class="mx-auto flex max-w-xl items-center justify-between gap-4 px-4 py-4">
            <div class="flex items-center gap-4">
                <Link href="/" class="text-sm font-semibold text-neutral-900">ホーム</Link>
                <nav class="flex items-center gap-3">
                    <Link href="/tasks" class="text-sm text-blue-600 hover:underline">Tasks</Link>
                    <Link v-if="user" href="/member" class="text-sm text-blue-600 hover:underline">Member</Link>
                </nav>
            </div>

            <div class="flex items-center gap-4">
                <template v-if="user">
                    <span class="text-sm text-neutral-600">{{ user.name }}</span>
                    <Form action="/logout" method="post">
                        <button type="submit" class="text-sm text-blue-600 hover:underline">ログアウト</button>
                    </Form>
                </template>
                <template v-else>
                    <Link href="/login" class="text-sm text-blue-600 hover:underline">ログイン</Link>
                    <Link href="/signup" class="text-sm text-blue-600 hover:underline">ユーザー登録</Link>
                </template>
            </div>
        </div>

        <div class="mx-auto max-w-xl px-4 pb-4">
            <h1 class="text-2xl font-bold text-neutral-900">{{ title }}</h1>
        </div>
    </header>
</template>
