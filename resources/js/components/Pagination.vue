<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ChevronLeft, ChevronRight } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import type { Paginated } from '@/types';

defineProps<{
    paginator: Paginated<unknown>;
}>();
</script>

<template>
    <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-sm text-muted-foreground">
            <template v-if="paginator.from !== null">
                Showing {{ paginator.from }} to {{ paginator.to }} of
                {{ paginator.total }}
            </template>
            <template v-else>No results</template>
        </p>

        <nav
            v-if="paginator.last_page > 1"
            class="flex items-center gap-1"
            aria-label="Pagination"
        >
            <Button
                variant="outline"
                size="icon-sm"
                :disabled="!paginator.prev_page_url"
                :as-child="!!paginator.prev_page_url"
                aria-label="Previous page"
            >
                <Link
                    v-if="paginator.prev_page_url"
                    :href="paginator.prev_page_url"
                    preserve-scroll
                >
                    <ChevronLeft />
                </Link>
                <ChevronLeft v-else />
            </Button>

            <template
                v-for="(link, index) in paginator.links.slice(1, -1)"
                :key="index"
            >
                <Button
                    v-if="link.url"
                    :variant="link.active ? 'default' : 'ghost'"
                    size="icon-sm"
                    as-child
                >
                    <Link
                        :href="link.url"
                        preserve-scroll
                        :aria-current="link.active ? 'page' : undefined"
                    >
                        {{ link.label }}
                    </Link>
                </Button>
                <span v-else class="px-1 text-sm text-muted-foreground">
                    …
                </span>
            </template>

            <Button
                variant="outline"
                size="icon-sm"
                :disabled="!paginator.next_page_url"
                :as-child="!!paginator.next_page_url"
                aria-label="Next page"
            >
                <Link
                    v-if="paginator.next_page_url"
                    :href="paginator.next_page_url"
                    preserve-scroll
                >
                    <ChevronRight />
                </Link>
                <ChevronRight v-else />
            </Button>
        </nav>
    </div>
</template>
