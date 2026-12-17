<script lang="ts">
  import Mark from '../components/Mark.svelte';
  import { t } from '../lib/copy';
</script>

<div class="about">
  <Mark size={96} />
  <p>{t.about}</p>
</div>

<style>
  .about {
    height: 100%;
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 20px;
    padding: 40px;
  }
  p {
    margin: 0;
    font: var(--t-title);
  }
</style>
