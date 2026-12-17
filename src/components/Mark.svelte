<script lang="ts">
  let { size = 16 }: { size?: number } = $props();
</script>

<!-- Same drawing as assets/mark.svg: a cat in glasses. -->
<svg class="mark" width={size} height={size} viewBox="0 0 64 64" aria-hidden="true">
  <path class="head" d="M14 26 L11 5 L26 17 Q32 15 38 17 L53 5 L50 26 Q56 34 55 44 Q53 58 32 59 Q11 58 9 44 Q8 34 14 26 Z" />
  <path class="line" d="M8.5 34 L14.5 36 M55.5 34 L49.5 36" />
  <rect class="lens" x="14.5" y="31" width="15" height="13" rx="4" />
  <rect class="lens" x="34.5" y="31" width="15" height="13" rx="4" />
  <path class="line" d="M29.5 35.5 Q32 33.5 34.5 35.5" fill="none" />
  <circle class="ink" cx="23" cy="38" r="2.2" />
  <circle class="ink" cx="43" cy="38" r="2.2" />
  <path class="ink" d="M29.6 49 L34.4 49 L32 52 Z" />
</svg>

<style>
  .mark {
    flex: none;
  }
  .head {
    fill: var(--accent);
  }
  .lens {
    fill: #ffffff;
    stroke: #1b1b1b;
    stroke-width: 3;
  }
  .line {
    stroke: #1b1b1b;
    stroke-width: 3;
    stroke-linecap: round;
  }
  .ink {
    fill: #1b1b1b;
  }
</style>
