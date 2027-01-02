<script setup lang="ts">
import { Form, Head } from '@inertiajs/vue3';

import Header from '../../components/Header.vue';
</script>

<template>
    <Head title="パスワード確認" />

    <div class="min-h-screen bg-white">
        <Header title="パスワード確認" />

        <main class="mx-auto flex max-w-xl flex-col justify-center px-4 py-10">
            <p class="text-sm text-neutral-600">ここから先のページに進むには、パスワードの確認が必要です。</p>

            <Form
                action="/confirm-password"
                method="post"
                :reset-on-error="['password']"
                class="mt-8 flex flex-col gap-5"
                v-slot="{ errors, processing }"
            >
                <div>
                    <label for="password" class="block text-sm font-medium text-neutral-900">パスワード</label>
                    <input
                        id="password"
                        type="password"
                        name="password"
                        autocomplete="current-password"
                        required
                        :aria-invalid="Boolean(errors.password)"
                        :aria-describedby="errors.password ? 'password-error' : undefined"
                        class="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                    />
                    <p v-if="errors.password" id="password-error" class="mt-2 text-sm text-red-600">
                        {{ errors.password }}
                    </p>
                </div>

                <button
                    type="submit"
                    :disabled="processing"
                    class="rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {{ processing ? '確認中...' : '確認する' }}
                </button>
            </Form>
        </main>
    </div>
</template>
