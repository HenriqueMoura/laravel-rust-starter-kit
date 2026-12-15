<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { BadgeCheck, UserPlus, Users } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import UserInfo from '@/components/UserInfo.vue';
import { formatDate } from '@/lib/utils';
import { dashboard, users } from '@/routes';
import type { User } from '@/types';

defineOptions({
    layout: {
        breadcrumbs: [
            {
                title: 'Dashboard',
                href: dashboard(),
            },
        ],
    },
});

const props = defineProps<{
    stats: {
        users: number;
        new_this_week: number;
        verified: number;
    };
    recentUsers: User[];
}>();

const cards = [
    {
        title: 'Total users',
        value: props.stats.users,
        description: 'Everyone with an account',
        icon: Users,
    },
    {
        title: 'New this week',
        value: props.stats.new_this_week,
        description: 'Created in the last 7 days',
        icon: UserPlus,
    },
    {
        title: 'Verified',
        value: props.stats.verified,
        description: 'With a confirmed email address',
        icon: BadgeCheck,
    },
];
</script>

<template>
    <div class="flex h-full flex-1 flex-col gap-4 overflow-x-auto p-4">
        <div class="grid auto-rows-min gap-4 md:grid-cols-3">
            <Card v-for="card in cards" :key="card.title">
                <CardHeader
                    class="flex flex-row items-center justify-between space-y-0"
                >
                    <CardDescription>{{ card.title }}</CardDescription>
                    <component
                        :is="card.icon"
                        class="size-4 text-muted-foreground"
                    />
                </CardHeader>
                <CardContent>
                    <div class="text-3xl font-semibold tracking-tight">
                        {{ card.value }}
                    </div>
                    <p class="mt-1 text-xs text-muted-foreground">
                        {{ card.description }}
                    </p>
                </CardContent>
            </Card>
        </div>

        <Card class="flex-1">
            <CardHeader
                class="flex flex-row items-center justify-between space-y-0"
            >
                <div class="space-y-1.5">
                    <CardTitle>Recent users</CardTitle>
                    <CardDescription>
                        The latest accounts created in the app
                    </CardDescription>
                </div>
                <Button variant="outline" size="sm" as-child>
                    <Link :href="users.index()">View all</Link>
                </Button>
            </CardHeader>
            <CardContent>
                <ul class="divide-y divide-border">
                    <li
                        v-for="user in recentUsers"
                        :key="user.id"
                        class="flex items-center gap-3 py-3 first:pt-0 last:pb-0"
                    >
                        <UserInfo :user="user" :show-email="true" />
                        <span class="text-xs text-muted-foreground">
                            {{ formatDate(user.created_at) }}
                        </span>
                    </li>
                </ul>
            </CardContent>
        </Card>
    </div>
</template>
