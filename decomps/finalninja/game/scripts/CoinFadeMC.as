package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1585")]
   public dynamic class CoinFadeMC extends MovieClip
   {
      
      public function CoinFadeMC()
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

