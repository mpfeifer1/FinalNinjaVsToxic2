package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1590")]
   public dynamic class HealthFadeMC extends MovieClip
   {
      
      public function HealthFadeMC()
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

