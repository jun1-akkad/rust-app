<script setup lang="ts">
import { Form, Head } from '@inertiajs/vue3';

import Header from '../../components/Header.vue';

type Task = {
    id: number;
    title: string;
    completed: boolean;
};

defineProps<{
    tasks: Task[];
}>();
</script>

<template>
    <Head title="Tasks" />

    <div class="min-h-screen bg-white">
        <Header title="Tasks" />

        <main class="mx-auto max-w-xl px-4 py-10">
            <Form action="/tasks" method="post" reset-on-success v-slot="{ errors, processing }">
                <div>
                    <div class="flex gap-2">
                        <label for="task-title" class="sr-only">Task title</label>
                        <input
                            id="task-title"
                            type="text"
                            name="title"
                            placeholder="Add a new task"
                            :aria-invalid="Boolean(errors.title)"
                            :aria-describedby="errors.title ? 'task-title-error' : undefined"
                            class="flex-1 rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900"
                        />
                        <button
                            type="submit"
                            :disabled="processing"
                            class="rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                        >
                            Add
                        </button>
                    </div>
                    <p v-if="errors.title" id="task-title-error" class="mt-2 text-sm text-red-600">
                        {{ errors.title }}
                    </p>
                </div>
            </Form>

            <ul class="mt-6 divide-y divide-neutral-200 border-t border-b border-neutral-200">
                <li v-for="task in tasks" :key="task.id" class="flex items-center justify-between gap-3 py-3">
                    <Form :action="`/tasks/${task.id}`" method="patch">
                        <button
                            type="submit"
                            :aria-pressed="task.completed"
                            class="text-left text-sm"
                            :class="task.completed ? 'text-neutral-400 line-through' : 'text-neutral-900'"
                        >
                            <span aria-hidden="true">{{ task.completed ? '[x] ' : '[ ] ' }}</span>
                            {{ task.title }}
                        </button>
                    </Form>

                    <Form :action="`/tasks/${task.id}`" method="delete">
                        <button
                            type="submit"
                            :aria-label="`Delete ${task.title}`"
                            class="text-xs text-red-600 hover:underline"
                        >
                            Delete
                        </button>
                    </Form>
                </li>
            </ul>
        </main>
    </div>
</template>
