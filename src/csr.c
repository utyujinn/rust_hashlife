// 疎な正方行列の構造体
typedef struct sparse_int_matrix {
    int v[MAX_SIZE];
    int col_index[MAX_SIZE];
    int compressed_row_index[D + 1];
} SparseIntMat;


// smatに値を設定
void set_smat(SparseIntMat *smat, int vals[][D]) {
  int idx=0;
  smat->compressed_row_index[0]=idx;
  for(int i=0;i<D;i++){
    for(int j=0;j<D;j++){
      if(vals[i][j]){
        smat->v[idx]=vals[i][j];
        smat->col_index[idx]=j;
        idx++;
      }
    }
    smat->compressed_row_index[i+1]=idx;
  }
}

// smatの中身をprind_dmatと同じように表示
void print_smat(SparseIntMat *smat) {
  printf("[");
  for(int i=0;i<D;i++){
    if(i!=0)printf(" ");
    int cnt=0;
    for(int j=smat->compressed_row_index[i];j<smat->compressed_row_index[i+1];j++){
      while(cnt<smat->col_index[j]){
        printf("0, ");
        cnt++;
      }
      printf("%d, ", smat->v[j]);
      cnt++;
    }
    while(cnt<D){
      printf("0, ");
      cnt++;
    }
    if (i!=D-1) {
      printf("\n");
    }
  }
  printf("]\n");
}

// y = A @ x を計算
void mul_smat_dvec(const SparseIntMat *A, const DenseIntVec *x, DenseIntVec *y) {
  for(int i=0;i<D;i++){
    y->elems[i]=0;
    for(int j=A->compressed_row_index[i];j<A->compressed_row_index[i+1];j++){
      y->elems[i]+=A->v[j]*x->elems[A->col_index[j]];
    }
  }
}

int main(int argc, char *argv[]) {
    SparseIntMat A2;  // 疎な正方行列。引数で指定したものが入る
    set_smat(&A2, vals_smat);
    print_smat(&A2);

    // y = A2 @ x  を計算。@は行列積。
    mul_smat_dvec(&A2, &x, &y);
    print_dvec(&y);


    return 0;
}
