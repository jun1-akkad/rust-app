<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

import Header from '../components/Header.vue';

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

    <div class="min-h-screen bg-white">
        <Header title="Home" />

        <main class="mx-auto max-w-xl px-4 py-10">
            <p v-if="auth.user" class="text-sm text-neutral-600">{{ auth.user.name }} としてログインしています。</p>

            <ul class="mt-6">
                <li>
                    <Link href="/tasks" class="text-sm text-blue-600 hover:underline">Tasks</Link>
                </li>
                <li>
                    <Link href="/welcome" class="text-sm text-blue-600 hover:underline">Welcome</Link>
                </li>
                <li>
                    <Link href="/settings/security" class="text-sm text-blue-600 hover:underline">Security</Link>
                </li>
                <li v-if="auth.user">
                    <Link href="/update-password" class="text-sm text-blue-600 hover:underline">Update Password</Link>
                </li>
            </ul>

            <p v-if="auth.via_remember" class="mt-4 text-sm text-neutral-600">ログイン状態を保持しています。</p>
        </main>
    </div>
</template>
