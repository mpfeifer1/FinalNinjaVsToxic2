package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1728")]
   public dynamic class FinishFadeMC extends MovieClip
   {
      
      public function FinishFadeMC()
      {
         super();
         addFrameScript(20,this.frame21);
      }
      
      internal function frame21() : *
      {
         parent.removeChild(this);
         stop();
      }
   }
}

