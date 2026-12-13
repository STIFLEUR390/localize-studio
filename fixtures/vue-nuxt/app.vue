<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
const title = t('home.title')
</script>

<template>
  <main>
    <h1>{{ $t('home.title') }}</h1>
    <p>Bienvenue dans la démonstration</p>
    <input placeholder="Rechercher" />
  </main>
</template>
