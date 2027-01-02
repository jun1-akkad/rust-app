<script setup lang="ts">
import { Form, Head, Link } from '@inertiajs/vue3';

type User = {
    id: number;
    name: string;
    email: string;
};

defineProps<{
    auth: {
        user: User | null;
        via_remember: boolean;
    };
}>();
</script>

<template>
    <Head title="Home" />

    <main class="mx-auto min-h-screen max-w-xl bg-white px-4 py-10">
        <div class="flex items-center justify-between gap-4">
            <h1 class="text-2xl font-bold text-neutral-900">Home</h1>

            <Form v-if="auth.user" action="/logout" method="post">
                <button type="submit" class="text-sm text-blue-600 hover:underline">ログアウト</button>
            </Form>
            <div v-else class="flex items-center gap-4">
                <Link href="/login" class="text-sm text-blue-600 hover:underline">ログイン</Link>
                <Link href="/signup" class="text-sm text-blue-600 hover:underline">ユーザー登録</Link>
            </div>
        </div>

        <p v-if="auth.user" class="mt-4 text-sm text-neutral-600">{{ auth.user.name }} としてログインしています。</p>

        <ul class="mt-6">
            <li>
                <Link href="/tasks" class="text-sm text-blue-600 hover:underline">Tasks</Link>
            </li>
            <li>
                <Link href="/welcome" class="text-sm text-blue-600 hover:underline">Welcome</Link>
            </li>
        </ul>

        <p v-if="auth.via_remember" class="mt-4 text-sm text-neutral-600">ログイン状態を保持しています。</p>
    </main>
</template>
