<script setup lang="ts">
import Heading from '@/components/Heading.vue';
import UserForm from '@/components/UserForm.vue';
import { users } from '@/routes';

defineOptions({
    layout: {
        breadcrumbs: [
            { title: 'Users', href: users.index() },
            { title: 'New user', href: users.create() },
        ],
    },
});
</script>

<template>
    <div class="px-4 py-6">
        <Heading
            title="New user"
            description="Create an account that can sign in to the app"
        />

        <UserForm />
    </div>
</template>
