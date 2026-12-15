<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import InputError from '@/components/InputError.vue';
import PasswordInput from '@/components/PasswordInput.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import { users } from '@/routes';
import type { User } from '@/types';

const props = defineProps<{
    user?: User;
}>();

const editing = !!props.user;
</script>

<template>
    <Form
        :action="user ? users.update(user.id) : users.store()"
        :method="user ? 'put' : 'post'"
        :reset-on-error="['password', 'password_confirmation']"
        class="max-w-xl space-y-6"
        v-slot="{ errors, processing }"
    >
        <div class="grid gap-2">
            <Label for="name">Name</Label>
            <Input
                id="name"
                name="name"
                :default-value="user?.name"
                required
                v-focus
                autocomplete="off"
                placeholder="Full name"
            />
            <InputError :message="errors.name" />
        </div>

        <div class="grid gap-2">
            <Label for="email">Email address</Label>
            <Input
                id="email"
                type="email"
                name="email"
                :default-value="user?.email"
                required
                autocomplete="off"
                placeholder="email@example.com"
            />
            <InputError :message="errors.email" />
        </div>

        <div class="grid gap-2">
            <Label for="password">
                {{ editing ? 'New password' : 'Password' }}
            </Label>
            <PasswordInput
                id="password"
                name="password"
                :required="!editing"
                autocomplete="new-password"
                :placeholder="
                    editing ? 'Leave blank to keep the current one' : 'Password'
                "
            />
            <InputError :message="errors.password" />
        </div>

        <div class="grid gap-2">
            <Label for="password_confirmation">Confirm password</Label>
            <PasswordInput
                id="password_confirmation"
                name="password_confirmation"
                :required="!editing"
                autocomplete="new-password"
                placeholder="Confirm password"
            />
            <InputError :message="errors.password_confirmation" />
        </div>

        <div class="flex items-center gap-3">
            <Button
                type="submit"
                :disabled="processing"
                data-test="save-user-button"
            >
                <Spinner v-if="processing" />
                {{ editing ? 'Save changes' : 'Create user' }}
            </Button>
            <Button variant="ghost" as-child>
                <Link :href="users.index()">Cancel</Link>
            </Button>
        </div>
    </Form>
</template>
