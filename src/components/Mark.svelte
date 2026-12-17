<script lang="ts">
  let { size = 16 }: { size?: number } = $props();
</script>

<!-- Same drawing as assets/mark.svg: a cat in glasses. -->
<svg class="mark" width={size} height={size} viewBox="0 0 64 64" aria-hidden="true">
  <path d="M17 27 Q12 15 13 9 Q14 5.5 18 7.5 L26.5 15.5 Q32 14 37.5 15.5 L46 7.5 Q50 5.5 51 9 Q52 15 47 27 Q55 34 55 43 Q55 58 32 58 Q9 58 9 43 Q9 34 17 27 Z" fill="#7B8895"/>
  <path d="M17.5 12 L24 17.5 L19.5 22 Z M46.5 12 L40 17.5 L44.5 22 Z" fill="#B7BFC7"/>
  <path d="M5 44 L15 45.5 M6 50 L15.5 48.5 M59 44 L49 45.5 M58 50 L48.5 48.5" stroke="#1B1B1B" stroke-width="1.8" stroke-linecap="round" opacity=".55"/>
  <circle cx="22.5" cy="36" r="7.2" fill="#FFFFFF" stroke="#1B1B1B" stroke-width="3"/><circle cx="41.5" cy="36" r="7.2" fill="#FFFFFF" stroke="#1B1B1B" stroke-width="3"/><path d="M29.7 35 Q32 33 34.3 35" fill="none" stroke="#1B1B1B" stroke-width="2.6" stroke-linecap="round"/>
  <circle cx="23" cy="36.5" r="2.4" fill="#1B1B1B"/><circle cx="42" cy="36.5" r="2.4" fill="#1B1B1B"/>
  <path d="M29.5 47.5 L34.5 47.5 L32 50 Z" fill="#1B1B1B"/><path d="M32 50 Q30 53 27.5 51.5 M32 50 Q34 53 36.5 51.5" fill="none" stroke="#1B1B1B" stroke-width="1.8" stroke-linecap="round"/>
</svg>

<style>
  .mark {
    flex: none;
  }
</style>
