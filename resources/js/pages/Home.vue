<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
</script>

<template>
    <Head title="Home" />

    <main class="mx-auto max-w-xl px-4 py-10">
        <h1 class="text-2xl font-bold text-neutral-900">Home</h1>

        <ul>
            <li>
                <Link href="/tasks" class="text-sm text-blue-600 hover:underline">Tasks</Link>
            </li>
            <li>
                <Link href="/welcome" class="text-sm text-blue-600 hover:underline">Welcome</Link>
            </li>
        </ul>
    </main>
</template>
