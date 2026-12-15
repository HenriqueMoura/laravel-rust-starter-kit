<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { home } from '@/routes';

defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();
</script>

<template>
    <div
        class="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-6 text-foreground"
    >
        <main class="flex items-center gap-4 text-muted-foreground">
            <span
                class="border-r border-border pr-4 text-lg font-medium text-foreground"
            >
                {{ error.status }}
            </span>
            <p class="text-sm">{{ error.message }}</p>
        </main>

        <Button variant="outline" size="sm" as-child>
            <Link :href="home()">Back to the app</Link>
        </Button>
    </div>
</template>
