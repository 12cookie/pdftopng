# PDF to PNG Converter - Kubernetes Deployment Guide

## Changes Made for Kubernetes

✅ **Bind address**: Changed from `127.0.0.1:3000` to `0.0.0.0:3000` (configurable via `BIND_ADDR` env var)  
✅ **Graceful shutdown**: Handles SIGTERM signals from Kubernetes  
✅ **Health endpoints**: Added `/health` and `/ready` for probes  
✅ **Worker pool**: Automatically scales based on CPU cores available to the pod

## Deployment Steps

### 1. Build Docker Image

```bash
# Build the image
docker build -t your-registry/pdftopng:latest .

# Test locally
docker run -p 3000:3000 your-registry/pdftopng:latest

# Push to your registry
docker push your-registry/pdftopng:latest
```

### 2. Deploy to Kubernetes

```bash
# Update k8s-deployment.yaml with your image registry
# Then apply:
kubectl apply -f k8s-deployment.yaml

# Check deployment status
kubectl get pods -l app=pdftopng
kubectl logs -f deployment/pdftopng
```

### 3. Test the Service

```bash
# Port forward for testing
kubectl port-forward service/pdftopng-service 3000:80

# Test health endpoint
curl http://localhost:3000/health

# Test PDF conversion (with base64 encoded PDF)
curl -X POST http://localhost:3000/convert \
  -H "Content-Type: text/plain" \
  -d "BASE64_ENCODED_PDF_HERE"
```

## Resource Planning

For **20 RPS** with **100ms target latency**:

| Avg PDF Time | CPU per Pod | Pods Needed | Total CPUs |
|--------------|-------------|-------------|------------|
| 50ms         | 1 CPU       | 2-3         | **2-3**    |
| 100ms        | 1 CPU       | 3-4         | **3-4**    |
| 200ms        | 2 CPU       | 3-4         | **6-8**    |
| 500ms        | 2 CPU       | 6-8         | **12-16**  |

### Recommended Configuration

```yaml
resources:
  requests:
    cpu: "1000m"      # 1 CPU = ~1-2 workers
    memory: "1Gi"
  limits:
    cpu: "2000m"      # 2 CPUs = ~2-4 workers
    memory: "2Gi"
```

## Monitoring

Watch logs for performance metrics:

```bash
kubectl logs -f deployment/pdftopng | grep -E "Worker|Request"
```

You'll see:
- `[Worker X] Processed Y pages in Z.ZZms` - Per-worker processing time
- `[Request] Total latency: X.XXms` - End-to-end latency

## Auto-scaling

The HPA (HorizontalPodAutoscaler) is configured to:
- Scale between 2-10 pods
- Target 70% CPU utilization
- Scale up when CPU > 70% or Memory > 80%

Monitor scaling:
```bash
kubectl get hpa pdftopng-hpa
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `BIND_ADDR` | `0.0.0.0:3000` | Server bind address |
| `RUST_LOG` | `info` | Log level (error, warn, info, debug) |

## Troubleshooting

### Pod fails to start
```bash
kubectl describe pod <pod-name>
kubectl logs <pod-name>
```

### High latency
- Check worker logs for processing times
- Increase CPU limits to add more workers
- Scale horizontally (more pods)

### Memory issues
- Monitor per-pod memory usage
- Adjust PDF target width (currently 1500px)
- Increase memory limits

## Production Checklist

- [ ] Set appropriate resource limits based on benchmarks
- [ ] Configure HPA min/max replicas for your load
- [ ] Set up Ingress/LoadBalancer for external access
- [ ] Enable monitoring (Prometheus, Grafana)
- [ ] Configure log aggregation
- [ ] Set up alerts for pod failures
- [ ] Test graceful shutdown during rolling updates
