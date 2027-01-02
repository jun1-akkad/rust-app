<script setup lang="ts">
import { Form, Head, Link } from '@inertiajs/vue3';
</script>

<template>
    <Head title="ユーザー登録" />

    <main class="mx-auto flex min-h-screen max-w-xl flex-col justify-center bg-white px-4 py-10">
        <h1 class="text-2xl font-bold text-neutral-900">ユーザー登録</h1>
        <p class="mt-2 text-sm text-neutral-600">名前、メールアドレス、パスワードを入力してください。</p>

        <Form
            action="/signup"
            method="post"
            :reset-on-error="['password', 'password_confirmation']"
            class="mt-8 flex flex-col gap-5"
            v-slot="{ errors, processing }"
        >
            <div>
                <label for="name" class="block text-sm font-medium text-neutral-900">名前</label>
                <input
                    id="name"
                    type="text"
                    name="name"
                    autocomplete="name"
                    required
                    :aria-invalid="Boolean(errors.name)"
                    :aria-describedby="errors.name ? 'name-error' : undefined"
                    class="mt-2 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                />
                <p v-if="errors.name" id="name-error" class="mt-2 text-sm text-red-600">
                    {{ errors.name }}
                </p>
            </div>

            <div>
                <label for="email" class="block text-sm font-medium text-neutral-900">メールアドレス</label>
                <input
                    id="email"
                    type="email"
                    name="email"
                    autocomplete="username"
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
                    >パスワード（確認）</label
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
                {{ processing ? '登録中...' : '登録する' }}
            </button>
        </Form>

        <p class="mt-6 text-sm text-neutral-600">
            すでにアカウントがある場合は
            <Link href="/login" class="text-blue-600 hover:underline">ログイン</Link>
        </p>
        <p class="mt-2 text-sm">
            <Link href="/" class="text-blue-600 hover:underline">ホームに戻る</Link>
        </p>
    </main>
</template>
