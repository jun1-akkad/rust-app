<script setup lang="ts">
import { Form, Head, Link } from '@inertiajs/vue3';

import Header from '../../components/Header.vue';

defineProps<{
    status?: string | null;
}>();
</script>

<template>
    <Head title="パスワード変更" />

    <div class="min-h-screen bg-white">
        <Header title="パスワード変更" />

        <main class="mx-auto flex max-w-xl flex-col justify-center px-4 py-10">
            <p class="text-sm text-neutral-600">現在のパスワードと、新しいパスワードを入力してください。</p>

            <p v-if="status" class="mt-4 text-sm text-green-700" role="status">
                {{ status }}
            </p>

            <Form
                action="/update-password"
                method="post"
                reset-on-success
                :reset-on-error="['current_password', 'password', 'password_confirmation']"
                class="mt-8 flex flex-col gap-5"
                v-slot="{ errors, processing }"
            >
                <div>
                    <label for="current_password" class="block text-sm font-medium text-neutral-900"
                        >現在のパスワード</label
                    >
                    <input
                        id="current_password"
                        type="password"
                        name="current_password"
                        autocomplete="current-password"
                        required
                        :aria-invalid="Boolean(errors.current_password)"
                        :aria-describedby="errors.current_password ? 'current-password-error' : undefined"
                        class="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                    />
                    <p v-if="errors.current_password" id="current-password-error" class="mt-2 text-sm text-red-600">
                        {{ errors.current_password }}
                    </p>
                </div>

                <div>
                    <label for="password" class="block text-sm font-medium text-neutral-900">新しいパスワード</label>
                    <input
                        id="password"
                        type="password"
                        name="password"
                        autocomplete="new-password"
                        required
                        :aria-invalid="Boolean(errors.password)"
                        :aria-describedby="errors.password ? 'password-error' : undefined"
                        class="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                    />
                    <p v-if="errors.password" id="password-error" class="mt-2 text-sm text-red-600">
                        {{ errors.password }}
                    </p>
                </div>

                <div>
                    <label for="password_confirmation" class="block text-sm font-medium text-neutral-900"
                        >新しいパスワード（確認）</label
                    >
                    <input
                        id="password_confirmation"
                        type="password"
                        name="password_confirmation"
                        autocomplete="new-password"
                        required
                        :aria-invalid="Boolean(errors.password_confirmation)"
                        :aria-describedby="errors.password_confirmation ? 'password-confirmation-error' : undefined"
                        class="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                    />
                    <p
                        v-if="errors.password_confirmation"
                        id="password-confirmation-error"
                        class="mt-2 text-sm text-red-600"
                    >
                        {{ errors.password_confirmation }}
                    </p>
                </div>

                <button
                    type="submit"
                    :disabled="processing"
                    class="rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {{ processing ? '変更中...' : '変更する' }}
                </button>
            </Form>

            <p class="mt-6 text-sm">
                <Link href="/" class="text-blue-600 hover:underline">ホームに戻る</Link>
            </p>
        </main>
    </div>
</template>
