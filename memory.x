MEMORY
{
    RAM : ORIGIN = 0x80000000, LENGTH = 32K
}

REGION_ALIAS("REGION_TEXT",   RAM);
REGION_ALIAS("REGION_RODATA", RAM);
REGION_ALIAS("REGION_DATA",   RAM);
REGION_ALIAS("REGION_BSS",    RAM);
REGION_ALIAS("REGION_HEAP",   RAM);
REGION_ALIAS("REGION_STACK",  RAM);

/* размеры из старого ld */

_heap_size = 1K;
_hart_stack_size = 1K;

/* один hart */
_max_hart_id = 0;

/* стек растёт сверху RAM */
_stack_start = ORIGIN(RAM) + LENGTH(RAM);