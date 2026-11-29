package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol394")]
   public dynamic class PlayerMC extends MovieClip
   {
      
      public var body:MovieClip;
      
      public function PlayerMC()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

