<script setup lang="ts">
import { Form, Head, Link } from '@inertiajs/vue3';

import Header from '../../components/Header.vue';
</script>

<template>
    <Head title="ログイン" />

    <div class="min-h-screen bg-white">
        <Header title="ログイン" />

        <main class="mx-auto flex max-w-xl flex-col justify-center px-4 py-10">
            <p class="text-sm text-neutral-600">
                メールアドレス(test@example.com)と、パスワード(pass)を入力してください。
            </p>

            <Form
                action="/login"
                method="post"
                :reset-on-error="['password']"
                class="mt-8 flex flex-col gap-5"
                v-slot="{ errors, processing }"
            >
                <div>
                    <label for="email" class="block text-sm font-medium text-neutral-900">メールアドレス</label>
                    <input
                        id="email"
                        type="email"
                        name="email"
                        autocomplete="username"
                        value="test@example.com"
                        required
                        :aria-invalid="Boolean(errors.email)"
                        :aria-describedby="errors.email ? 'email-error' : undefined"
                        class="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                    />
                    <p v-if="errors.email" id="email-error" class="mt-2 text-sm text-red-600">
                        {{ errors.email }}
                    </p>
                </div>

                <div>
                    <label for="password" class="block text-sm font-medium text-neutral-900">パスワード</label>
                    <input
                        id="password"
                        type="password"
                        name="password"
                        autocomplete="current-password"
                        value="pass"
                        required
                        :aria-invalid="Boolean(errors.password)"
                        :aria-describedby="errors.password ? 'password-error' : undefined"
                        class="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                    />
                    <p v-if="errors.password" id="password-error" class="mt-2 text-sm text-red-600">
                        {{ errors.password }}
                    </p>
                </div>

                <label class="flex items-center gap-2 text-sm text-neutral-700">
                    <input type="checkbox" name="remember" class="size-4 rounded border-neutral-300" />
                    ログイン状態を保持する
                </label>

                <button
                    type="submit"
                    :disabled="processing"
                    class="rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {{ processing ? 'ログイン中...' : 'ログイン' }}
                </button>
            </Form>

            <p class="mt-6 text-sm text-neutral-600">
                アカウントがない場合は
                <Link href="/signup" class="text-blue-600 hover:underline">ユーザー登録</Link>
            </p>
            <p class="mt-2 text-sm">
                <Link href="/" class="text-blue-600 hover:underline">ホームに戻る</Link>
            </p>
        </main>
    </div>
</template>
