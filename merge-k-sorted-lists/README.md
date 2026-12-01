# 23. Merge k Sorted Lists

**Difficulty:** Hard\
**Topics:** Linked List, Divide and Conquer, Heap (Priority Queue),
Merge Sort

## Problem Description

You are given an array of `k` linked-lists `lists`, each linked-list is
sorted in ascending order.

Merge all the linked-lists into one sorted linked-list and return it.

## Examples

### Example 1

**Input:**

```text
lists = [[1,4,5],[1,3,4],[2,6]]
```

**Output:**

```text
[1,1,2,3,4,4,5,6]
```

**Explanation:**

The linked-lists are:

```text
1 -> 4 -> 5
1 -> 3 -> 4
2 -> 6
```

Merging them into one sorted linked list produces:

```text
1 -> 1 -> 2 -> 3 -> 4 -> 4 -> 5 -> 6
```

### Example 2

**Input:**

```text
lists = []
```

**Output:**

```text
[]
```

### Example 3

**Input:**

```text
lists = [[]]
```

**Output:**

```text
[]
```

## Constraints

- `k == lists.length`
- `0 <= k <= 10^4`
- `0 <= lists[i].length <= 500`
- `-10^4 <= lists[i][j] <= 10^4`
- `lists[i]` is sorted in ascending order.
- The sum of `lists[i].length` will not exceed `10^4`.

## Reference

https://leetcode.com/problems/merge-k-sorted-lists/description/
