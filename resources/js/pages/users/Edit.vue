<script setup lang="ts">
import { resetLayoutProps, setLayoutProps } from '@inertiajs/vue3';
import { onUnmounted } from 'vue';
import Heading from '@/components/Heading.vue';
import UserForm from '@/components/UserForm.vue';
import { users } from '@/routes';
import type { User } from '@/types';

const props = defineProps<{
    user: User;
}>();

setLayoutProps({
    breadcrumbs: [
        { title: 'Users', href: users.index() },
        { title: props.user.name, href: users.edit(props.user.id) },
    ],
});

// A form submission keeps the page's state, so the breadcrumbs would follow the redirect...
onUnmounted(resetLayoutProps);
</script>

<template>
    <div class="px-4 py-6">
        <Heading
            title="Edit user"
            description="Update the account's details or set a new password"
        />

        <UserForm :user="user" :key="user.id" />
    </div>
</template>
