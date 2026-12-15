<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { Pencil, Plus, Search, Trash2 } from '@lucide/vue';
import { useDebounceFn } from '@vueuse/core';
import { computed, ref } from 'vue';
import Pagination from '@/components/Pagination.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from '@/components/ui/table';
import UserInfo from '@/components/UserInfo.vue';
import { formatDate } from '@/lib/utils';
import { users as routes } from '@/routes';
import type { Paginated, User } from '@/types';

defineOptions({
    layout: {
        breadcrumbs: [
            {
                title: 'Users',
                href: routes.index(),
            },
        ],
    },
});

const props = defineProps<{
    users: Paginated<User>;
    filters: {
        search: string | null;
    };
}>();

const page = usePage();
const currentUserId = computed(() => page.props.auth.user.id);

const search = ref(props.filters.search ?? '');

const applySearch = useDebounceFn(() => {
    router.get(routes.index(), search.value ? { search: search.value } : {}, {
        preserveState: true,
        preserveScroll: true,
        replace: true,
    });
}, 300);

const userToDelete = ref<User | null>(null);
const deleting = ref(false);

function destroy() {
    if (!userToDelete.value) {
        return;
    }

    router.delete(routes.destroy(userToDelete.value.id), {
        preserveScroll: true,
        onStart: () => (deleting.value = true),
        onFinish: () => {
            deleting.value = false;
            userToDelete.value = null;
        },
    });
}
</script>

<template>
    <div class="flex flex-col gap-6 px-4 py-6">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <header class="space-y-0.5">
                <h2 class="text-xl font-semibold tracking-tight">Users</h2>
                <p class="text-sm text-muted-foreground">
                    Manage who can sign in to the app
                </p>
            </header>

            <Button as-child data-test="new-user-button">
                <Link :href="routes.create()">
                    <Plus />
                    New user
                </Link>
            </Button>
        </div>

        <div class="relative max-w-sm">
            <Search
                class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground"
            />
            <Input
                v-model="search"
                type="search"
                class="pl-9"
                placeholder="Search by name or email"
                aria-label="Search users"
                @update:model-value="applySearch"
            />
        </div>

        <div class="overflow-hidden rounded-lg border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>User</TableHead>
                        <TableHead class="hidden md:table-cell">
                            Created
                        </TableHead>
                        <TableHead class="w-0 text-right">Actions</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow v-for="user in users.data" :key="user.id">
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <UserInfo :user="user" :show-email="true" />
                                <Badge
                                    v-if="user.id === currentUserId"
                                    variant="secondary"
                                >
                                    You
                                </Badge>
                            </div>
                        </TableCell>
                        <TableCell
                            class="hidden text-muted-foreground md:table-cell"
                        >
                            {{ formatDate(user.created_at) }}
                        </TableCell>
                        <TableCell>
                            <div class="flex justify-end gap-1">
                                <Button variant="ghost" size="icon-sm" as-child>
                                    <Link
                                        :href="routes.edit(user.id)"
                                        :aria-label="`Edit ${user.name}`"
                                    >
                                        <Pencil />
                                    </Link>
                                </Button>
                                <Button
                                    variant="ghost"
                                    size="icon-sm"
                                    class="text-destructive hover:text-destructive"
                                    :disabled="user.id === currentUserId"
                                    :aria-label="`Delete ${user.name}`"
                                    @click="userToDelete = user"
                                >
                                    <Trash2 />
                                </Button>
                            </div>
                        </TableCell>
                    </TableRow>

                    <TableRow v-if="users.data.length === 0">
                        <TableCell
                            colspan="3"
                            class="h-24 text-center text-muted-foreground"
                        >
                            No users found.
                        </TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>

        <Pagination :paginator="users" />

        <Dialog
            :open="userToDelete !== null"
            @update:open="(open) => !open && (userToDelete = null)"
        >
            <DialogContent>
                <DialogHeader class="space-y-3">
                    <DialogTitle>Delete {{ userToDelete?.name }}?</DialogTitle>
                    <DialogDescription>
                        This account will be permanently deleted and will no
                        longer be able to sign in. This cannot be undone.
                    </DialogDescription>
                </DialogHeader>

                <DialogFooter class="gap-2">
                    <Button variant="secondary" @click="userToDelete = null">
                        Cancel
                    </Button>
                    <Button
                        variant="destructive"
                        :disabled="deleting"
                        data-test="confirm-delete-user-button"
                        @click="destroy"
                    >
                        Delete user
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    </div>
</template>
