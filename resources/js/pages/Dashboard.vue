<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

import Header from '../components/Header.vue';
</script>

<template>
    <Head title="Dashboard" />

    <div class="min-h-screen bg-white">
        <Header title="Dashboard" />

        <main class="mx-auto min-h-screen max-w-xl bg-white px-4 py-10">
            <p class="text-sm text-neutral-600">ダッシュボード</p>
        </main>
    </div>
</template>
