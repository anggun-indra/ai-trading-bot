import { useQuery, useMutation, UseQueryOptions } from '@tanstack/react-query';
import axios from 'axios';

const client = axios.create({
  baseURL: '/api',
  timeout: 10000,
  headers: { 'Content-Type': 'application/json' },
});

export function useApi<T>(
  url: string,
  refetchInterval?: number | false,
  options?: Partial<UseQueryOptions<T>>,
) {
  return useQuery<T>({
    queryKey: [url],
    queryFn: async () => {
      const res = await client.get<T>(url);
      return res.data;
    },
    refetchInterval: refetchInterval,
    ...options,
  });
}

export function useMutate<TData, TVariables = unknown>(
  url: string,
  method: 'post' | 'put' | 'delete' = 'post',
) {
  return useMutation<TData, Error, TVariables>({
    mutationFn: async (variables: TVariables) => {
      // For DELETE, variables is the path segment (order ID)
      const reqUrl = method === 'delete' ? `${url}/${variables}` : url;
      const res = await client.request<TData>({
        url: reqUrl,
        method,
        data: method !== 'delete' ? variables : undefined,
      });
      return res.data;
    },
  });
}

// Typed helpers
export function useList<T>(url: string, refetchMs?: number) {
  return useApi<{ items: T[]; count: number }>(url, refetchMs);
}